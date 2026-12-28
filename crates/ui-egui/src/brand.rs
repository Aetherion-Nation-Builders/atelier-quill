//! The VectorCraft brand mark: the app icon (the engraved dragon, `assets/app-icon/`, see its
//! README). The PNG carries the icon's rounded corners; it is decoded once and shared by the app
//! bar's `Picture`, which takes it at the size it is drawn ([`image_at`]), and the About box.
//!
//! The title bar's About button shows the Atelier mark (`assets/brand/atelier-mark.png`); [`ArtcraftMark`] draws it.

use std::sync::{Arc, OnceLock};

use craft::theme::Rgba;
use craft::ui::contract::MemoProps;
use craft::ui::primitives::{Glyph, Revision, TextureStore, TextureStoreOptions};
use craft::ui::style::UiTokens;
use egui::{Color32, ColorImage, Painter, Pos2, Rect, Vec2};

/// 128 px: sharp at 44 pt on a 2× display.
const ICON_PNG: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/ai.storyteller.vectorcraft.png");

/// The key a `Picture` stores the brand mark's texture under.
pub(crate) const BRAND_KEY: u64 = 0x5643_4252_414e_4421;

/// The store that holds the Atelier mark's texture for each size it is drawn at.
const ARTCRAFT_MARK_STORE: &str = "atelier-mark";

/// Atelier: the title bar's About button shows the Atelier mark (the hidden sun, `assets/brand/atelier-mark.png`, our
/// own artwork) where upstream shows the ArtCraft trademark, which this repository does not carry. One ochre version,
/// 256 px square on a transparent ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum MarkColor {
    Ochre,
}

impl MarkColor {
    /// The one supplied color, whatever the ground.
    fn on(_ground: Rgba) -> MarkColor {
        MarkColor::Ochre
    }

    /// The color of the file's solid pixels.
    fn ink(self) -> Rgba {
        match self {
            MarkColor::Ochre => Rgba::rgb(0xd9, 0xa4, 0x41),
        }
    }

    fn png(self) -> &'static [u8] {
        match self {
            MarkColor::Ochre => include_bytes!("../../../assets/brand/atelier-mark.png"),
        }
    }
}

/// The pixels of a PNG (one transparent pixel if it couldn't be decoded, which tests rule out).
fn decode(png: &[u8]) -> ColorImage {
    match craft_image_codecs::decode_as(craft_image_codecs::Format::Png, png) {
        Ok(img) => ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8()),
        Err(_) => ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The brand mark's image, decoded on first use.
pub(crate) fn image() -> Arc<ColorImage> {
    static IMAGE: OnceLock<Arc<ColorImage>> = OnceLock::new();
    IMAGE.get_or_init(|| Arc::new(decode(ICON_PNG))).clone()
}

/// The square `image` scaled to `side` pixels a side, each pixel a weighted average of the area around it.
fn scaled(image: &ColorImage, side: u32) -> ColorImage {
    let [w, h] = image.size;
    let Some(source) = image::RgbaImage::from_raw(w as u32, h as u32, image.as_raw().to_vec()) else { return image.clone() };
    // The pixels are premultiplied, so the transparent ground does not darken the edges.
    let small = image::imageops::resize(&source, side, side, image::imageops::FilterType::Triangle);
    ColorImage::from_rgba_premultiplied([side as usize, side as usize], &small)
}

/// The brand mark's image at `side` pixels a side, for a `Picture` drawn at that size: its texture has no mipmaps.
pub(crate) fn image_at(side: usize) -> ColorImage {
    scaled(&image(), side as u32)
}

/// The Atelier mark as the icon of a button on the title bar. The bar's color picks the supplied
/// mark; hover and press leave it as it is, and it never flips. Its texture has one texel for each pixel it covers, because textures have no mipmaps.
#[derive(MemoProps)]
pub(crate) struct ArtcraftMark;

/// The mark the title bar's button shows.
pub(crate) static ARTCRAFT_MARK: ArtcraftMark = ArtcraftMark;

impl Glyph for ArtcraftMark {
    fn paint(&self, painter: &Painter, tokens: &UiTokens, rect: Rect, _color: Color32, _mirrored: bool) {
        let per_point = painter.pixels_per_point();
        let side = (rect.width().min(rect.height()) * per_point).round().max(1.0);
        let corner = (rect.center() * per_point - Vec2::splat(side / 2.0)).round();
        let place = Rect::from_min_size(Pos2::new(corner.x / per_point, corner.y / per_point), Vec2::splat(side / per_point));
        let color = MarkColor::on(tokens.color.surface.background);
        let store = TextureStore::<(MarkColor, u32)>::in_context(painter.ctx(), ARTCRAFT_MARK_STORE, TextureStoreOptions::default());
        let texture = store.get_or_put(painter.ctx(), (color, side as u32), Revision::default(), || scaled(&decode(color.png()), side as u32));
        painter.image(texture.id, place, texture.uv(), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A broken or replaced asset falls back to one transparent pixel, and the bar and About lose
    /// their mark.
    #[test]
    fn the_icon_is_not_the_transparent_fallback() {
        let img = image();
        let [w, h] = img.size;
        assert!(w > 1 && h > 1, "{:?}", img.size);
        let centre = img.pixels[(h / 2) * w + w / 2].a();
        assert_eq!(centre, 255, "the centre is opaque");
        assert!(img.pixels[0].a() < centre, "the rounded corner is more transparent than the centre");
    }

    /// At the title bar's size the icon has the asked side, and averages the pixels it covers: its mean color is the
    /// full image's, which a sample of single pixels misses.
    #[test]
    fn the_icon_scaled_for_the_bar_keeps_its_mean_color() {
        let mean = |image: &ColorImage| {
            let sums =
                image.pixels.iter().fold([0.0_f64; 3], |sum, p| [sum[0] + f64::from(p.r()), sum[1] + f64::from(p.g()), sum[2] + f64::from(p.b())]);
            sums.map(|sum| sum / image.pixels.len() as f64)
        };
        let small = image_at(16);
        assert_eq!(small.size, [16, 16]);
        let (full, small) = (mean(&image()), mean(&small));
        let largest = full.iter().zip(small).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        assert!(largest < 1.5, "{full:?} became {small:?}");
    }

    /// At a size the title bar draws, each supplied mark is still a solid shape in its own color on a clear ground: not
    /// the transparent fallback, and not faded by the scaling.
    #[test]
    fn the_scaled_artcraft_mark_keeps_its_color_and_clear_ground() {
        for color in [MarkColor::Ochre] {
            let small = scaled(&decode(color.png()), 40);
            assert_eq!(small.size, [40, 40]);
            assert_eq!(small.pixels[0].a(), 0, "the corner is clear");
            let ink = color.ink();
            let near = |p: &Color32| p.a() == 255 && p.to_array().iter().zip(ink.0).all(|(a, b)| a.abs_diff(b) <= 2);
            assert!(small.pixels.iter().any(near), "{color:?}: no solid pixel in {ink:?}");
        }
    }
}
