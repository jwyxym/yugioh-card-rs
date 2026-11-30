use std::collections::BTreeMap;
use tiny_skia::{
    Color, FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, SpreadMode,
    Stroke, Transform,
};
use ttf_parser::{Face, GlyphId, OutlineBuilder};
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
}

impl<'a> FontSet<'a> {
    fn new(text: &Text, fonts: &'a Fonts<'a>) -> Self {
        let mut keys = text.font_keys();
        Self {
            main: &fonts[keys.next().unwrap().as_str()],
            fallback: if text.fallback.is_empty() { None } else { keys.next().map(|key| &fonts[key.as_str()]) },
            ruby: fonts.get("yugioh/font/ygo-tip.ttf"),
        }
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
            .filter_map(|c| self.glyph(c))
            .map(|(face, id)| {
                f32::from(face.glyph_hor_advance(id).unwrap_or(0)) * size
                    / f32::from(face.units_per_em())
            })
            .sum()
    }

    fn width_with_spacing(&self, value: &str, size: f32, spacing: f32) -> f32 {
        let gaps: usize = value.graphemes(true).count().saturating_sub(1);
        self.width(value, size) + spacing * gaps as f32
    }

    fn outline_with_spacing(&self, mut x: f32, y: f32, value: &str, size: f32, spacing: f32, builder: &mut PathBuilder) {
        for grapheme in value.graphemes(true) {
            self.outline(x, y, grapheme, size, builder);
            x += self.width(grapheme, size) + spacing;
        }
    }

    fn outline(&self, x: f32, y: f32, value: &str, size: f32, builder: &mut PathBuilder) {
        self.outline_spaced(x, y, value, size, 0.0, builder);
    }

    fn outline_spaced(&self, mut x: f32, y: f32, value: &str, size: f32, spacing: f32, builder: &mut PathBuilder) {
        for (face, id) in value.chars().filter_map(|c| self.glyph(c)) {
            let scale = size / f32::from(face.units_per_em());
            face.outline_glyph(
                id,
                &mut GlyphOutline {
                    path: builder,
                    x,
                    y,
                    scale,
                },
            );
            x += f32::from(face.glyph_hor_advance(id).unwrap_or(0)) * scale + spacing;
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
) -> Vec<Run<'a>> {
    let ruby_font: FontSet<'_> = FontSet { main: font.ruby.unwrap_or(font.main), fallback: Some(font.main), ruby: None };
    let make_run = |text, reading| Run {
        text,
        reading,
        width: font.width_with_spacing(text, size, spacing).max(ruby_font.width(reading, ruby)),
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
            push_plain(&mut result, &rest[..index], font, size, wrap_width, spacing);
            result.push(make_run(base, if ruby > 0.0 { reading } else { "" }));
            rest = &after[end + 1..];
            plain = 0;
        } else {
            plain = index + 1;
        }
    }
    push_plain(&mut result, rest, font, size, wrap_width, spacing);
    result
}

fn push_plain<'a>(
    runs: &mut Vec<Run<'a>>,
    text: &'a str,
    font: &FontSet<'_>,
    size: f32,
    wrap_width: f32,
    spacing: f32,
) {
    for token in text.split_word_bounds() {
        let width: f32 = font.width_with_spacing(token, size, spacing);
        if width <= wrap_width {
            runs.push(Run {
                text: token,
                reading: "",
                width,
            });
        } else {
            runs.extend(token.graphemes(true).map(|text| Run {
                text,
                reading: "",
                width: font.width(text, size),
            }));
        }
    }
}

struct Line<'a> {
    runs: Vec<Run<'a>>,
    width: f32,
    justify: bool,
}

fn line(mut runs: Vec<Run<'_>>, justify: bool, spacing: f32) -> Line<'_> {
    while runs.last().is_some_and(|run| run.space()) {
        runs.pop();
    }
    let width: f32 = runs.iter().map(|run| run.width).sum::<f32>() + spacing * runs.len().saturating_sub(1) as f32;
    Line {
        runs,
        width,
        justify,
    }
}

fn layout<'a>(text: &'a Text, font: &FontSet<'_>, size: f32, ruby: f32, spacing: f32) -> Vec<Line<'a>> {
    let mut lines = Vec::new();
    for (index, segment) in text.value.split('\n').enumerate() {
        let wrap = text.wrap && !text.compress.contains(&(index + 1));
        let limit = if wrap {
            text.area.w as f32
        } else {
            f32::INFINITY
        };
        let mut current = Vec::new();
        let mut width = 0.0;
        for run in runs(segment.trim_end_matches('\r'), font, size, ruby, limit, spacing) {
            if wrap && !current.is_empty() && !run.space() && width + spacing + run.width > limit {
                lines.push(line(std::mem::take(&mut current), true, spacing));
                width = 0.0;
            }
            if !current.is_empty() || !run.space() {
                width += run.width + if current.is_empty() { 0.0 } else { spacing };
                current.push(run);
            }
        }
        lines.push(line(current, false, spacing));
    }
    lines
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
) {
    let spaces = line.runs.iter().any(|run| run.space());
    let ruby_font: FontSet<'_> = FontSet { main: font.ruby.unwrap_or(font.main), fallback: Some(font.main), ruby: None };
    for (index, run) in line.runs.iter().enumerate() {
        let text_width: f32 = font.width_with_spacing(run.text, size, letter_spacing);
        font.outline_with_spacing(
            x + (run.width - text_width) / 2.0,
            baseline,
            run.text,
            size,
            letter_spacing,
            path,
        );
        if !run.reading.is_empty() {
            let reading_width: f32 = ruby_font.width(run.reading, ruby);
            let gaps: usize = run.reading.chars().count().saturating_sub(1);
            let spacing: f32 = if run.text.chars().count() > 1 && gaps > 0 {
                ((run.width * 0.9 - reading_width) / gaps as f32).max(0.0).min(size - ruby / 2.0)
            } else { 0.0 };
            let width: f32 = reading_width + spacing * gaps as f32;
            ruby_font.outline_spaced(
                x + (run.width - width) / 2.0,
                baseline - size * 0.84 + ruby_offset,
                run.reading,
                ruby,
                spacing,
                ruby_path,
            );
        }
        x += run.width;
        if index + 1 < line.runs.len() {
            x += letter_spacing;
        }
        if !spaces || run.space() {
            x += gap;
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
    let mut size = text.size.min(text.area.h as f32 / 1.14);
    let mut ruby = text.ruby * size / text.size;
    let leading: f32 = text.line_height_scale * if ruby > 0.0 && text.value.contains('(') {
        1.36
    } else {
        1.15
    };
    let mut spacing: f32 = (text.letter_spacing * size / text.size).max(-size * 0.5);
    let mut lines = layout(text, &font, size, ruby, spacing);
    while lines.len() as f32 * size * leading > text.area.h as f32 && size > 2.0 {
        let factor = (text.area.h as f32 / (lines.len() as f32 * size * leading)).clamp(0.72, 0.96);
        size *= factor;
        ruby *= factor;
        spacing = (text.letter_spacing * size / text.size).max(-size * 0.5);
        lines = layout(text, &font, size, ruby, spacing);
    }
    let max_width = text.area.w as f32;
    let left = text.area.x as f32;
    for (index, line) in lines.iter().enumerate() {
        let shrink = if line.width > max_width {
            max_width / line.width
        } else {
            1.0
        };
        let remainder = (max_width - line.width * shrink).max(0.0);
        let x = match text.align {
            Align::Center => left + remainder / 2.0,
            Align::Right => left + remainder,
            _ => left,
        };
        let spaces = line.runs.iter().filter(|run| run.space()).count();
        let gaps = if spaces == 0 {
            line.runs.len().saturating_sub(1)
        } else {
            spaces
        };
        let gap = if text.align == Align::Justify && line.justify && gaps > 0 {
            (remainder / gaps as f32).min(size * 0.35)
        } else {
            0.0
        };
        let baseline = text.area.y as f32 + size * 0.84 + index as f32 * size * leading;
        let mut path = PathBuilder::new();
        let mut ruby_path: PathBuilder = PathBuilder::new();
        outline_line(&mut path, &mut ruby_path, line, &font, (size, ruby), 0.0, baseline, gap, text.ruby_offset * size / text.size, spacing);
        let line_transform: Transform = Transform::from_row(shrink, 0.0, 0.0, 1.0, x, 0.0).post_concat(transform);
        paint(
            canvas,
            text,
            path,
            baseline,
            size,
            line_transform,
        )?;
        paint_ruby(canvas, text, ruby_path, baseline - size * 0.84 + text.ruby_offset * size / text.size, ruby, line_transform)?;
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
        runs(&text.value, &font, text.size, text.ruby, f32::INFINITY, 0.0),
        false,
        0.0,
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
