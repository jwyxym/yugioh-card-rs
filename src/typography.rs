use std::collections::BTreeMap;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode,
    Stroke, Transform,
};
use ttf_parser::{Face, GlyphId, OutlineBuilder};
use unicode_linebreak::linebreaks;
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    render::draw_sprite,
    scene::{Align, Text},
};

pub(crate) type Fonts<'a> = BTreeMap<&'a str, Face<'a>>;

struct FontSet<'a> {
    main: &'a Face<'a>,
    fallback: Option<&'a Face<'a>>,
    ruby: Option<&'a Face<'a>>,
    legacy: bool,
}

impl<'a> FontSet<'a> {
    fn new(text: &Text, fonts: &'a Fonts<'a>) -> Self {
        let mut keys = text.font_keys();
        let main: &Face<'_> = &fonts[keys.next().unwrap().as_str()];
        let units: u16 = main.units_per_em();
        let legacy: bool = text.legacy_spacing && ['日', 'あ'].into_iter().all(|character| {
            main.glyph_index(character).and_then(|glyph| main.glyph_hor_advance(glyph)).is_none_or(|advance| advance == units)
        });
        Self {
            main,
            fallback: if text.fallback.is_empty() { None } else { keys.next().map(|key| &fonts[key.as_str()]) },
            ruby: fonts.get(text.ruby_font),
            legacy,
        }
    }

    fn glyph_metrics(&self, face: &Face<'_>, id: GlyphId, character: char) -> (f32, f32) {
        let advance: f32 = f32::from(face.glyph_hor_advance(id).unwrap_or(0));
        let code: u32 = character as u32;
        let han: bool = matches!(code, 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x2fa1f);
        let kana: bool = matches!(code, 0x3040..=0x30ff | 0x31f0..=0x31ff | 0x1b000..=0x1b16f);
        let extra: bool = matches!(character, '々' | '〆' | '゛' | '゜' | 'ゝ' | 'ゞ' | 'ー');
        if self.legacy && (((han || kana) && character.is_alphabetic()) || extra) {
            if let Some(bounds) = face.glyph_bounding_box(id) {
                let left: f32 = f32::from(bounds.x_min);
                let right: f32 = advance - f32::from(bounds.x_max);
                let padding: f32 = if han { 30.0 * f32::from(face.units_per_em()) / 1024.0 } else { 0.0 };
                let new_left: f32 = (left * 0.5 + padding).ceil();
                let new_right: f32 = (right * 0.5 + padding).ceil();
                let width: f32 = advance + new_left - left + new_right - right;
                if width > 0.0 && bounds.x_max > bounds.x_min {
                    return (width, new_left - left);
                }
            }
        }
        (advance, 0.0)
    }

    fn glyph(&self, character: char) -> Option<(&Face<'a>, GlyphId)> {
        let face = self.main;
        face.glyph_index(character)
            .map(|id| (face, id))
            .or_else(|| {
                self.fallback
                    .and_then(|face| face.glyph_index(character).map(|id| (face, id)))
            })
            .or_else(|| face.glyph_index('\u{fffd}').map(|id| (face, id)))
            .or_else(|| face.glyph_index('?').map(|id| (face, id)))
    }

    fn width(&self, value: &str, size: f32) -> f32 {
        value
            .chars()
            .filter_map(|c| self.glyph(c).map(|(face, id)| (c, face, id)))
            .map(|(character, face, id)| {
                self.glyph_metrics(face, id, character).0 * size
                    / f32::from(face.units_per_em())
            })
            .sum()
    }

    fn width_with_spacing(&self, value: &str, size: f32, spacing: f32, word_spacing: f32) -> f32 {
        let gaps: usize = value.graphemes(true).count().saturating_sub(1);
        let spaces: usize = value.chars().filter(|character| *character == ' ').count();
        self.width(value, size) + spacing * gaps as f32 + word_spacing * spaces as f32
    }

    fn outline_with_spacing(&self, mut x: f32, y: f32, value: &str, size: f32, spacing: f32, word_spacing: f32, builder: &mut PathBuilder) {
        for grapheme in value.graphemes(true) {
            self.outline(x, y, grapheme, size, builder);
            x += self.width(grapheme, size) + spacing + if grapheme == " " { word_spacing } else { 0.0 };
        }
    }

    fn outline(&self, x: f32, y: f32, value: &str, size: f32, builder: &mut PathBuilder) {
        self.outline_spaced(x, y, value, size, 0.0, builder);
    }

    fn outline_spaced(&self, mut x: f32, y: f32, value: &str, size: f32, spacing: f32, builder: &mut PathBuilder) {
        for (character, face, id) in value.chars().filter_map(|c| self.glyph(c).map(|(face, id)| (c, face, id))) {
            let scale = size / f32::from(face.units_per_em());
            let (advance, offset): (f32, f32) = self.glyph_metrics(face, id, character);
            face.outline_glyph(
                id,
                &mut GlyphOutline {
                    path: builder,
                    x: x + offset * scale,
                    y,
                    scale,
                },
            );
            x += advance * scale + spacing;
        }
    }
}

struct GlyphOutline<'a> {
    path: &'a mut PathBuilder,
    x: f32,
    y: f32,
    scale: f32,
}

impl OutlineBuilder for GlyphOutline<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.path
            .move_to(self.x + x * self.scale, self.y - y * self.scale);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.path
            .line_to(self.x + x * self.scale, self.y - y * self.scale);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.path.quad_to(
            self.x + x1 * self.scale,
            self.y - y1 * self.scale,
            self.x + x * self.scale,
            self.y - y * self.scale,
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.path.cubic_to(
            self.x + x1 * self.scale,
            self.y - y1 * self.scale,
            self.x + x2 * self.scale,
            self.y - y2 * self.scale,
            self.x + x * self.scale,
            self.y - y * self.scale,
        );
    }
    fn close(&mut self) {
        self.path.close();
    }
}

#[derive(Clone, Copy)]
struct Run<'a> {
    text: &'a str,
    reading: &'a str,
    width: f32,
}

impl Run<'_> {
    fn space(self) -> bool {
        self.text.chars().all(char::is_whitespace)
    }
}

fn runs<'a>(
    value: &'a str,
    font: &FontSet<'_>,
    size: f32,
    ruby: f32,
    wrap_width: f32,
    spacing: f32,
    word_spacing: f32,
    scale_x: f32,
) -> Vec<Run<'a>> {
    let ruby_font: FontSet<'_> = FontSet { main: font.ruby.unwrap_or(font.main), fallback: Some(font.main), ruby: None, legacy: false };
    let make_run = |text, reading| Run {
        text,
        reading,
        width: font.width_with_spacing(text, size, spacing, word_spacing).max(ruby_font.width(reading, ruby) * 0.6 / scale_x),
    };
    let mut result = Vec::new();
    let mut rest = value;
    let mut plain = 0;
    while let Some(index) = rest[plain..].find('[').map(|index| index + plain) {
        let after = &rest[index + 1..];
        if let Some(end) = after.find(']')
            && let Some((base, reading)) = after[..end]
                .strip_suffix(')')
                .and_then(|s| s.split_once('('))
            && !base.is_empty()
            && !reading.is_empty()
            && !base.contains('[')
        {
            push_plain(&mut result, &rest[..index], font, size, wrap_width, spacing, word_spacing, scale_x);
            result.push(make_run(base, if ruby > 0.0 { reading } else { "" }));
            rest = &after[end + 1..];
            plain = 0;
        } else {
            plain = index + 1;
        }
    }
    push_plain(&mut result, rest, font, size, wrap_width, spacing, word_spacing, scale_x);
    result
}

fn push_plain<'a>(
    runs: &mut Vec<Run<'a>>,
    text: &'a str,
    font: &FontSet<'_>,
    size: f32,
    wrap_width: f32,
    spacing: f32,
    word_spacing: f32,
    scale_x: f32,
) {
    let mut start: usize = 0;
    for (end, _) in linebreaks(text) {
        let token: &str = &text[start..end];
        start = end;
        if token.is_empty() {
            continue;
        }
        let content: &str = token.trim_end_matches(' ');
        let spaces: &str = &token[content.len()..];
        for part in [content, spaces] {
            if part.is_empty() {
                continue;
            }
            let mut start: usize = 0;
            if scale_x < 1.0 {
                for (index, character) in part.char_indices() {
                    if is_unscaled_symbol(character) {
                        push_plain_part(runs, &part[start..index], font, size, wrap_width, spacing, word_spacing, scale_x);
                        let end: usize = index + character.len_utf8();
                        push_plain_part(runs, &part[index..end], font, size, wrap_width, spacing, word_spacing, scale_x);
                        start = end;
                    }
                }
            }
            push_plain_part(runs, &part[start..], font, size, wrap_width, spacing, word_spacing, scale_x);
        }
    }
}

fn is_unscaled_symbol(character: char) -> bool {
    matches!(character, '●' | '①' | '②' | '③' | '④' | '⑤' | '⑥' | '⑦' | '⑧' | '⑨' | '⑩')
}

fn push_plain_part<'a>(runs: &mut Vec<Run<'a>>, text: &'a str, font: &FontSet<'_>, size: f32, wrap_width: f32, spacing: f32, word_spacing: f32, scale_x: f32) {
    if text.is_empty() {
        return;
    }
    let fixed: bool = text.chars().count() == 1 && text.chars().next().is_some_and(is_unscaled_symbol);
    let width: f32 = font.width_with_spacing(text, size, spacing, word_spacing) / if fixed { scale_x } else { 1.0 };
    if width <= wrap_width {
        runs.push(Run { text, reading: "", width });
    } else {
        runs.extend(text.graphemes(true).map(|value| Run {
            text: value,
            reading: "",
            width: font.width_with_spacing(value, size, 0.0, word_spacing) / if value.chars().next().is_some_and(is_unscaled_symbol) { scale_x } else { 1.0 },
        }));
    }
}

struct Line<'a> {
    runs: Vec<Run<'a>>,
    width: f32,
    justify: bool,
    scale_x: f32,
}

fn line(mut runs: Vec<Run<'_>>, justify: bool, spacing: f32, scale_x: f32) -> Line<'_> {
    while runs.last().is_some_and(|run| run.space()) {
        runs.pop();
    }
    let width: f32 = runs.iter().map(|run| run.width).sum::<f32>() + spacing * runs.len().saturating_sub(1) as f32;
    Line {
        runs,
        width,
        justify,
        scale_x,
    }
}

fn can_break_between(left: &str, right: &str) -> bool {
    let previous: Option<char> = left.chars().next_back();
    let next: Option<char> = right.chars().next();
    if let (Some(previous), Some(next)) = (previous, next) {
        let pair: String = [previous, next].into_iter().collect();
        linebreaks(&pair).any(|(index, _)| index == previous.len_utf8())
    } else {
        true
    }
}

fn layout<'a>(text: &'a Text, font: &FontSet<'_>, size: f32, ruby: f32, spacing: f32, word_spacing: f32, last_scale: f32) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    let segment_count: usize = text.value.split('\n').count();
    for (index, segment) in text.value.split('\n').enumerate() {
        let wrap = text.wrap && !text.compress.contains(&(index + 1));
        let scale_x: f32 = if wrap && index + 1 == segment_count { last_scale } else { 1.0 };
        let limit = if wrap {
            text.area.w as f32 / scale_x
        } else {
            f32::INFINITY
        };
        let mut current = Vec::new();
        let mut width = 0.0;
        for run in runs(segment.trim_end_matches('\r'), font, size, ruby, limit, spacing, word_spacing, scale_x) {
            if wrap && !current.is_empty() && !run.space() && width + spacing + run.width > limit {
                let blocked: bool = current.last().is_some_and(|previous: &Run<'_>| !can_break_between(previous.text, run.text));
                if blocked && current.len() > 1 {
                    let previous: Run<'_> = current.pop().expect("nonempty line");
                    lines.push(line(std::mem::take(&mut current), true, spacing, scale_x));
                    width = previous.width;
                    current.push(previous);
                } else {
                    lines.push(line(std::mem::take(&mut current), true, spacing, scale_x));
                    width = 0.0;
                }
            }
            if !current.is_empty() || !run.space() {
                width += run.width + if current.is_empty() { 0.0 } else { spacing };
                current.push(run);
            }
        }
        lines.push(line(current, false, spacing, scale_x));
    }
    lines
}

fn fit_layout<'a>(text: &'a Text, font: &FontSet<'_>, size: f32, ruby: f32, spacing: f32, word_spacing: f32, height: f32, leading: f32) -> Vec<Line<'a>> {
    let original: Vec<Line<'a>> = layout(text, font, size, ruby, spacing, word_spacing, 1.0);
    if !text.fit_horizontal || original.len() as f32 * size * leading <= height {
        return original;
    }
    let mut low: f32 = 0.0;
    let mut high: f32 = 1.0;
    let mut best: Option<Vec<Line<'a>>> = None;
    for _ in 0..32 {
        let candidate: f32 = (low + high) / 2.0;
        if candidate <= 0.0 || candidate == low || candidate == high {
            break;
        }
        let lines: Vec<Line<'a>> = layout(text, font, size, ruby, spacing, word_spacing, candidate);
        if lines.len() as f32 * size * leading > height {
            high = candidate;
        } else {
            low = candidate;
            best = Some(lines);
            if high - low <= 0.01 {
                break;
            }
        }
    }
    best.unwrap_or(original)
}

fn outline_line(
    path: &mut PathBuilder,
    ruby_path: &mut PathBuilder,
    line: &Line<'_>,
    font: &FontSet<'_>,
    (size, ruby): (f32, f32),
    mut x: f32,
    baseline: f32,
    gap: f32,
    ruby_offset: f32,
    letter_spacing: f32,
    word_spacing: f32,
    render_scale: f32,
) {
    let ruby_font: FontSet<'_> = FontSet { main: font.ruby.unwrap_or(font.main), fallback: Some(font.main), ruby: None, legacy: false };
    for (index, run) in line.runs.iter().enumerate() {
        let fixed: bool = line.scale_x < 1.0 && run.text.chars().count() == 1 && run.text.chars().next().is_some_and(is_unscaled_symbol);
        let text_scale: f32 = if fixed { 1.0 / render_scale } else { 1.0 };
        let text_width: f32 = font.width_with_spacing(run.text, size, letter_spacing, word_spacing) * text_scale;
        let text_x: f32 = x + (run.width - text_width) / 2.0;
        if fixed {
            let mut fixed_path: PathBuilder = PathBuilder::new();
            font.outline_with_spacing(0.0, baseline, run.text, size, letter_spacing, word_spacing, &mut fixed_path);
            if let Some(fixed_path) = fixed_path.finish().and_then(|value| value.transform(Transform::from_row(text_scale, 0.0, 0.0, 1.0, text_x, 0.0))) {
                path.push_path(&fixed_path);
            }
        } else {
            font.outline_with_spacing(text_x, baseline, run.text, size, letter_spacing, word_spacing, path);
        }
        if !run.reading.is_empty() {
            let natural_width: f32 = ruby_font.width(run.reading, ruby);
            let reading_scale: f32 = if natural_width > 0.0 {
                (run.width * render_scale / natural_width).clamp(0.6, 1.0) / render_scale
            } else { 1.0 };
            let reading_width: f32 = natural_width * reading_scale;
            let gaps: usize = run.reading.chars().count().saturating_sub(1);
            let spacing: f32 = if run.text.chars().count() > 1 && gaps > 0 {
                ((run.width * 0.9 - reading_width) / gaps as f32).max(0.0).min(size - ruby / 2.0)
            } else { 0.0 };
            let width: f32 = reading_width + spacing * gaps as f32;
            let mut reading_path: PathBuilder = PathBuilder::new();
            ruby_font.outline_spaced(0.0, baseline - size * 0.84 + ruby_offset, run.reading, ruby, spacing / reading_scale, &mut reading_path);
            if let Some(reading_path) = reading_path.finish().and_then(|value| value.transform(Transform::from_row(reading_scale, 0.0, 0.0, 1.0, x + (run.width - width) / 2.0, 0.0))) {
                ruby_path.push_path(&reading_path);
            }
        }
        x += run.width;
        if index + 1 < line.runs.len() {
            x += letter_spacing + gap;
        }
    }
}

pub(crate) fn draw(
    canvas: &mut Pixmap,
    text: &Text,
    fonts: &Fonts<'_>,
    transform: Transform,
) -> Result<(), String> {
    let font = FontSet::new(text, fonts);
    let height: f32 = text.area.h as f32 + text.height_fraction;
    let mut size = text.size.min(height / 1.14);
    let mut ruby = text.ruby * size / text.size;
    let leading: f32 = text.line_height_scale * text.line_height.unwrap_or(if ruby > 0.0 && text.value.contains('(') {
        1.36
    } else {
        1.15
    });
    let mut spacing: f32 = (text.letter_spacing * size / text.size).max(-size * 0.5);
    let mut word_spacing: f32 = text.word_spacing * size / text.size;
    let mut lines = fit_layout(text, &font, size, ruby, spacing, word_spacing, height, leading);
    if let Some(small_font_size) = text.small_font_size {
        let scale_x: f32 = lines.last().map_or(1.0, |line| line.scale_x);
        if (scale_x < 0.7 || lines.len() as f32 * size * leading > height) && small_font_size < size {
            let small: f32 = small_font_size.min(height / 1.14);
            let small_ruby: f32 = text.ruby * small / text.size;
            let small_spacing: f32 = (text.letter_spacing * small / text.size).max(-small * 0.5);
            let small_word_spacing: f32 = text.word_spacing * small / text.size;
            let small_lines: Vec<Line<'_>> = fit_layout(text, &font, small, small_ruby, small_spacing, small_word_spacing, height, leading);
            if small_lines.len() as f32 * small * leading <= height {
                size = small;
                ruby = small_ruby;
                spacing = small_spacing;
                word_spacing = small_word_spacing;
                lines = small_lines;
            }
        }
    }
    while lines.len() as f32 * size * leading > height && size > 2.0 {
        let factor = (height / (lines.len() as f32 * size * leading)).clamp(0.72, 0.96);
        size *= factor;
        ruby *= factor;
        spacing = (text.letter_spacing * size / text.size).max(-size * 0.5);
        word_spacing = text.word_spacing * size / text.size;
        lines = fit_layout(text, &font, size, ruby, spacing, word_spacing, height, leading);
    }
    let max_width = text.area.w as f32;
    let left = text.area.x as f32;
    for (index, line) in lines.iter().enumerate() {
        let shrink: f32 = if line.width * line.scale_x > max_width {
            max_width / line.width
        } else {
            line.scale_x
        };
        let remainder = (max_width - line.width * shrink).max(0.0);
        let x = match text.align {
            Align::Center => left + remainder / 2.0,
            Align::Right => left + remainder,
            _ => left,
        };
        let gaps: usize = line.runs.len().saturating_sub(1);
        let gap: f32 = if text.align == Align::Justify && (line.justify || line.scale_x < 1.0) && gaps > 0 {
            remainder / shrink / gaps as f32
        } else {
            0.0
        };
        let shift: f32 = text.baseline_shift * size / text.size;
        let baseline = text.area.y as f32 + text.y_fraction + size * 0.84 + shift + index as f32 * size * leading;
        let mut path = PathBuilder::new();
        let mut ruby_path: PathBuilder = PathBuilder::new();
        outline_line(&mut path, &mut ruby_path, line, &font, (size, ruby), 0.0, baseline, gap, text.ruby_offset * size / text.size - shift, spacing, word_spacing, shrink);
        let line_transform: Transform = Transform::from_row(shrink, 0.0, 0.0, 1.0, x, 0.0).post_concat(transform);
        paint(
            canvas,
            text,
            path,
            baseline,
            size,
            line_transform,
        )?;
        paint_ruby(canvas, text, ruby_path, baseline - size * 0.84 + text.ruby_offset * size / text.size - shift, ruby, line_transform)?;
    }
    Ok(())
}

pub(crate) fn draw_label(
    canvas: &mut Pixmap,
    text: &Text,
    icon: Option<&Pixmap>,
    suffix: &str,
    fonts: &Fonts<'_>,
    transform: Transform,
) -> Result<(), String> {
    let font = FontSet::new(text, fonts);
    let line = line(
        runs(&text.value, &font, text.size, text.ruby, f32::INFINITY, 0.0, 0.0, 1.0),
        false,
        0.0,
        1.0,
    );
    let suffix_width = font.width(suffix, text.size);
    let icon_width = icon.map_or(0.0, |image| image.width() as f32 + 12.0);
    let x = text.area.x as f32
        + if text.align == Align::Right {
            text.area.w as f32 - line.width - suffix_width - icon_width
        } else {
            0.0
        };
    let baseline = text.area.y as f32 + text.size * 0.84;
    let mut path = PathBuilder::new();
    let mut ruby_path: PathBuilder = PathBuilder::new();
    outline_line(
        &mut path,
        &mut ruby_path,
        &line,
        &font,
        (text.size, text.ruby),
        x,
        baseline,
        0.0,
        text.ruby_offset,
        0.0,
        0.0,
        1.0,
    );
    if let Some(icon) = icon {
        draw_sprite(
            canvas,
            icon,
            (x + line.width + 6.0).round() as i32,
            (baseline - icon.height() as f32 * 0.82).round() as i32,
            transform,
        );
    }
    font.outline(
        x + line.width + icon_width,
        baseline,
        suffix,
        text.size,
        &mut path,
    );
    paint(canvas, text, path, baseline, text.size, transform)?;
    paint_ruby(canvas, text, ruby_path, baseline - text.size * 0.84 + text.ruby_offset, text.ruby, transform)
}

fn paint_ruby(canvas: &mut Pixmap, text: &Text, path: PathBuilder, baseline: f32, size: f32, transform: Transform) -> Result<(), String> {
    if let Some(path) = path.finish() {
        let mut paint: Paint<'_> = Paint::default();
        let fill: Color = color(&text.fill)?;
        paint.set_color(fill);
        if let Some(end) = &text.gradient {
            if let Some(shader) = LinearGradient::new(
                Point::from_xy(0.0, baseline - size * 0.82),
                Point::from_xy(0.0, baseline),
                vec![GradientStop::new(0.0, fill), GradientStop::new(1.0, color(end)?)],
                SpreadMode::Pad,
                Transform::identity(),
            ) {
                paint.shader = shader;
            }
            if text.stroke > 0.0 {
                let mut stroke_paint: Paint<'_> = Paint::default();
                stroke_paint.set_color(color(&text.stroke_color)?);
                let stroke: Stroke = Stroke { width: size * 0.05, ..Default::default() };
                canvas.stroke_path(&path, &stroke_paint, &stroke, transform, None);
            }
        }
        let bold: Stroke = Stroke { width: size * 0.04, ..Default::default() };
        canvas.stroke_path(&path, &paint, &bold, transform, None);
        canvas.fill_path(&path, &paint, FillRule::Winding, transform, None);
    }
    Ok(())
}

fn paint(
    canvas: &mut Pixmap,
    text: &Text,
    path: PathBuilder,
    baseline: f32,
    size: f32,
    transform: Transform,
) -> Result<(), String> {
    let fill = color(&text.fill)?;
    let mut paint = Paint::default();
    paint.set_color(fill);
    if let Some(end) = &text.gradient {
        let end = color(end)?;
        if let Some(shader) = LinearGradient::new(
            Point::from_xy(0.0, baseline - size * 0.82),
            Point::from_xy(0.0, baseline),
            vec![GradientStop::new(0.0, fill), GradientStop::new(1.0, end)],
            SpreadMode::Pad,
            Transform::identity(),
        ) {
            paint.shader = shader;
        }
    }
    if let Some(path) = path.finish() {
        if text.stroke > 0.0 {
            let mut stroke_paint = Paint::default();
            stroke_paint.set_color(color(&text.stroke_color)?);
            let stroke = Stroke {
                width: text.stroke,
                ..Default::default()
            };
            canvas.stroke_path(&path, &stroke_paint, &stroke, transform, None);
        }
        canvas.fill_path(&path, &paint, FillRule::Winding, transform, None);
    }
    Ok(())
}

fn color(value: &str) -> Result<Color, String> {
    let value = value.trim().to_ascii_lowercase();
    let rgba = match value.as_str() {
        "black" => Some([0, 0, 0, 255]),
        "white" => Some([255, 255, 255, 255]),
        "red" => Some([255, 0, 0, 255]),
        "green" => Some([0, 128, 0, 255]),
        "blue" => Some([0, 0, 255, 255]),
        "gold" => Some([255, 215, 0, 255]),
        "silver" => Some([192, 192, 192, 255]),
        "transparent" => Some([0, 0, 0, 0]),
        _ => value.strip_prefix('#').and_then(|hex| {
            let digits = hex
                .chars()
                .map(|c| c.to_digit(16).map(|d| d as u8))
                .collect::<Option<Vec<_>>>()?;
            match digits.as_slice() {
                [r, g, b] => Some([r * 17, g * 17, b * 17, 255]),
                [r, g, b, a] => Some([r * 17, g * 17, b * 17, a * 17]),
                [r, s, g, t, b, u] => Some([r * 16 + s, g * 16 + t, b * 16 + u, 255]),
                [r, s, g, t, b, u, a, v] => Some([r * 16 + s, g * 16 + t, b * 16 + u, a * 16 + v]),
                _ => None,
            }
        }),
    };
    let [r, g, b, a] =
        rgba.ok_or_else(|| format!("unsupported text color: {value:?}; use a hex color"))?;
    Ok(Color::from_rgba8(r, g, b, a))
}
