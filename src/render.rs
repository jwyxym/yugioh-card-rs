use image::{ImageReader, RgbaImage};
use std::collections::{BTreeMap, BTreeSet};
use std::io::Cursor;
use tiny_skia::{
    FillRule, FilterQuality, IntSize, Mask, PathBuilder, Pixmap, PixmapPaint, Transform,
};

use crate::{
    Card,
    scene::{self, Area, Layer},
    typography,
};

impl Card {
    /// Paths relative to the prepared asset root. Artwork is supplied separately.
    pub fn required_assets(&self) -> Result<Vec<String>, String> {
        self.validate()?;
        let mut keys = BTreeSet::new();
        for layer in scene::build(self) {
            match layer {
                Layer::Sprite { key, .. } => {
                    keys.insert(key);
                }
                Layer::Text(text) => keys.extend(text.font_keys()),
                Layer::Label { text, icon, .. } => {
                    keys.extend(text.font_keys());
                    keys.extend(icon);
                }
                Layer::Artwork(_) => {}
            }
        }
        Ok(keys.into_iter().collect())
    }

    /// Whether an artwork layer is visible for this card.
    pub fn uses_artwork(&self) -> bool {
        match self.kind {
            crate::CardKind::YugiohBack => false,
            crate::CardKind::FieldCenter => !self.data.render_back_side,
            _ => true,
        }
    }

    /// Render a card as PNG. The resolver yields bytes for each required asset once.
    /// Pass encoded PNG, JPEG or WebP artwork separately, or `None` for a blank artwork area.
    pub fn render_png<T: AsRef<[u8]>>(
        &self,
        mut load: impl FnMut(&str) -> Result<T, String>,
        artwork: Option<&[u8]>,
    ) -> Result<Vec<u8>, String> {
        let keys = self.required_assets()?;
        let (width, height) = self.output_dimensions()?;
        let (native_width, native_height) = self.kind.dimensions();
        let transform = Transform::from_scale(
            width as f32 / native_width as f32,
            height as f32 / native_height as f32,
        );
        let mut canvas = Pixmap::new(width, height).ok_or("cannot allocate card canvas")?;
        let mut images = BTreeMap::new();
        let mut fonts = BTreeMap::new();
        for key in keys {
            let bytes = load(&key).map_err(|error| format!("could not load {key}: {error}"))?;
            if key.ends_with(".ttf") {
                fonts.insert(key, bytes);
            } else {
                let sprite = decode(bytes.as_ref())
                    .map_err(|error| format!("invalid sprite {key}: {error}"))?;
                images.insert(key, premultiply(sprite)?);
            }
        }
        let fonts = fonts
            .iter()
            .map(|(key, bytes)| {
                ttf_parser::Face::parse(bytes.as_ref(), 0)
                    .map(|face| (key.as_str(), face))
                    .map_err(|error| format!("invalid font {key}: {error}"))
            })
            .collect::<Result<BTreeMap<_, _>, _>>()?;
        let artwork = artwork
            .filter(|_| self.uses_artwork())
            .map(decode)
            .transpose()
            .map_err(|error| format!("invalid artwork: {error}"))?;
        let mut empty: bool = true;
        for layer in scene::build(self) {
            match layer {
                Layer::Sprite { key, x, y, right } => {
                    let image = &images[&key];
                    let x = if right { x - image.width() as i32 } else { x };
                    if empty && x == 0 && y == 0 && transform.is_identity()
                        && image.width() == width && image.height() == height
                    {
                        canvas.data_mut().copy_from_slice(image.data());
                    } else {
                        draw_sprite(&mut canvas, image, x, y, transform);
                    }
                }
                Layer::Artwork(area) => {
                    if let Some(artwork) = &artwork {
                        draw_artwork(&mut canvas, artwork, area, transform)?;
                    }
                }
                Layer::Text(text) => {
                    typography::draw(&mut canvas, &text, &fonts, transform)?;
                }
                Layer::Label { text, icon, suffix } => {
                    let icon = icon.as_ref().map(|key| &images[key]);
                    typography::draw_label(&mut canvas, &text, icon, suffix, &fonts, transform)?;
                }
            }
            empty = false;
        }
        if self.data.round_corners {
            let mut mask = Mask::new(width, height).ok_or("cannot allocate corner mask")?;
            let path = rounded_card(native_width as f32, native_height as f32);
            mask.fill_path(&path, FillRule::Winding, true, transform);
            canvas.apply_mask(&mask);
        }
        canvas
            .encode_png()
            .map_err(|error| format!("could not encode PNG: {error}"))
    }
}

fn decode(bytes: &[u8]) -> Result<RgbaImage, String> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(128 * 1024 * 1024);
    reader.limits(limits);
    reader
        .decode()
        .map(|image| image.into_rgba8())
        .map_err(|error| error.to_string())
}

fn premultiply(image: RgbaImage) -> Result<Pixmap, String> {
    let size = IntSize::from_wh(image.width(), image.height()).ok_or("invalid image dimensions")?;
    let mut pixels = image.into_raw();
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    Pixmap::from_vec(pixels, size).ok_or_else(|| "invalid image buffer".into())
}

pub(crate) fn draw_sprite(
    canvas: &mut Pixmap,
    sprite: &Pixmap,
    x: i32,
    y: i32,
    transform: Transform,
) {
    let paint = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    };
    canvas.draw_pixmap(x, y, sprite.as_ref(), &paint, transform, None);
}

fn draw_artwork(
    canvas: &mut Pixmap,
    image: &RgbaImage,
    area: Area,
    transform: Transform,
) -> Result<(), String> {
    let (width, height) = image.dimensions();
    let (crop_x, crop_w, crop_h) =
        if u64::from(width) * u64::from(area.h) > u64::from(height) * u64::from(area.w) {
            let crop_w = (height * area.w / area.h).max(1);
            ((width - crop_w) / 2, crop_w, height)
        } else {
            (0, width, (width * area.h / area.w).max(1))
        };
    let crop = image::imageops::crop_imm(image, crop_x, 0, crop_w, crop_h).to_image();
    let artwork = premultiply(crop)?;
    let fit = Transform::from_row(
        area.w as f32 / crop_w as f32,
        0.0,
        0.0,
        area.h as f32 / crop_h as f32,
        area.x as f32,
        area.y as f32,
    );
    draw_sprite(canvas, &artwork, 0, 0, fit.post_concat(transform));
    Ok(())
}

fn rounded_card(width: f32, height: f32) -> tiny_skia::Path {
    let mut path = PathBuilder::new();
    let radius = 24.0;
    path.move_to(radius, 0.0);
    path.line_to(width - radius, 0.0);
    path.quad_to(width, 0.0, width, radius);
    path.line_to(width, height - radius);
    path.quad_to(width, height, width - radius, height);
    path.line_to(radius, height);
    path.quad_to(0.0, height, 0.0, height - radius);
    path.line_to(0.0, radius);
    path.quad_to(0.0, 0.0, radius, 0.0);
    path.close();
    path.finish().expect("card dimensions are nonzero")
}
