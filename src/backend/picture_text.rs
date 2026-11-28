//! Lays out and draws the picture editor's text in Inter, the font the app
//! bundles, so the editor's preview and the written file draw the same
//! letters on every machine.
//!
//! Letters are placed one after another by their advance, with no shaping:
//! no kerning, no ligatures, and no right-to-left or complex scripts. A
//! character Inter has no glyph for, such as an emoji, is left out.

use skrifa::instance::{Location, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider};

/// Inter's weight for text on a picture: semibold reads over a busy photo.
const WEIGHT: f32 = 600.0;
/// Room around the letters, inside the background, as a share of the size.
pub const PADDING: f32 = 0.3;
/// The background's corner radius, as a share of the size.
const ROUNDING: f32 = 0.25;

/// Inter at the weight text is drawn in.
fn font() -> Option<(FontRef<'static>, Location)> {
    let font = FontRef::new(fastframe_fonts::INTER).ok()?;
    let location = font.axes().location([("wght", WEIGHT)]);
    Some((font, location))
}

/// A text laid out at a size, measured from its block's top-left corner,
/// padding included.
pub struct Laid {
    /// The block's width and height, padding included.
    pub size: [f32; 2],
    /// Each glyph and where its baseline starts.
    glyphs: Vec<(GlyphId, [f32; 2])>,
}

/// Lays `text` out at `size` pixels, a line per `\n`.
pub fn lay_out(text: &str, size: f32) -> Laid {
    let pad = size * PADDING;
    let lines = text.split('\n').count() as f32;
    let Some((font, location)) = font() else {
        return Laid {
            size: [2.0 * pad, lines * size + 2.0 * pad],
            glyphs: Vec::new(),
        };
    };
    let em = Size::new(size);
    let metrics = font.metrics(em, &location);
    let advances = font.glyph_metrics(em, &location);
    let charmap = font.charmap();
    let line_height = metrics.ascent - metrics.descent + metrics.leading;
    let mut glyphs = Vec::new();
    let mut widest = 0.0f32;
    for (row, line) in text.split('\n').enumerate() {
        let baseline = pad + metrics.ascent + row as f32 * line_height;
        let mut x = pad;
        for character in line.chars() {
            let Some(id) = charmap.map(character) else {
                continue;
            };
            glyphs.push((id, [x, baseline]));
            x += advances.advance_width(id).unwrap_or(0.0);
        }
        widest = widest.max(x - pad);
    }
    Laid {
        size: [widest + 2.0 * pad, lines * line_height + 2.0 * pad],
        glyphs,
    }
}

/// The letters' colour on a background in `ink`: black on a light ink,
/// white on a dark one.
pub fn on_ink([r, g, b]: [u8; 3]) -> [u8; 3] {
    let light = 299 * u32::from(r) + 587 * u32::from(g) + 114 * u32::from(b) > 150_000;
    if light { [17, 17, 17] } else { [255, 255, 255] }
}

/// Fills a text into `layer`: its background in `ink` when `backed`, and its
/// letters. `place` carries the block's own pixels, top-left corner at the
/// origin, to the layer's. Answers whether anything was drawn: a text of
/// only spaces, or of letters Inter lacks, draws nothing.
pub fn draw(
    layer: &mut tiny_skia::Pixmap,
    text: &str,
    size: f32,
    ink: [u8; 3],
    backed: bool,
    place: tiny_skia::Transform,
) -> bool {
    let laid = lay_out(text, size);
    let Some((font, location)) = font() else {
        return false;
    };
    let outlines = font.outline_glyphs();
    let mut letters = tiny_skia::PathBuilder::new();
    for (id, [x, y]) in &laid.glyphs {
        if let Some(glyph) = outlines.get(*id) {
            let mut pen = Pen {
                path: &mut letters,
                at: [*x, *y],
            };
            // A glyph that fails to draw is left out, as a missing one is.
            let _ = glyph.draw(DrawSettings::unhinted(Size::new(size), &location), &mut pen);
        }
    }
    let Some(letters) = letters.finish() else {
        return false;
    };
    let mut paint = tiny_skia::Paint {
        anti_alias: true,
        ..Default::default()
    };
    let colour = if backed {
        let [r, g, b] = ink;
        paint.set_color_rgba8(r, g, b, u8::MAX);
        if let Some(back) = rounded(laid.size, size * ROUNDING) {
            layer.fill_path(&back, &paint, tiny_skia::FillRule::Winding, place, None);
        }
        on_ink(ink)
    } else {
        ink
    };
    let [r, g, b] = colour;
    paint.set_color_rgba8(r, g, b, u8::MAX);
    layer.fill_path(&letters, &paint, tiny_skia::FillRule::Winding, place, None);
    true
}

/// A `[width, height]` rectangle at the origin with rounded corners.
fn rounded([width, height]: [f32; 2], radius: f32) -> Option<tiny_skia::Path> {
    let r = radius.min(width / 2.0).min(height / 2.0).max(0.0);
    let mut path = tiny_skia::PathBuilder::new();
    path.move_to(r, 0.0);
    path.line_to(width - r, 0.0);
    path.quad_to(width, 0.0, width, r);
    path.line_to(width, height - r);
    path.quad_to(width, height, width - r, height);
    path.line_to(r, height);
    path.quad_to(0.0, height, 0.0, height - r);
    path.line_to(0.0, r);
    path.quad_to(0.0, 0.0, r, 0.0);
    path.close();
    path.finish()
}

/// Carries a glyph's outline, in font units turned to pixels with y up from
/// its baseline, into the block's pixels, y down.
struct Pen<'a> {
    path: &'a mut tiny_skia::PathBuilder,
    at: [f32; 2],
}

impl Pen<'_> {
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (self.at[0] + x, self.at[1] - y)
    }
}

impl OutlinePen for Pen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let ((cx, cy), (x, y)) = (self.point(cx, cy), self.point(x, y));
        self.path.quad_to(cx, cy, x, y);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let ((cx0, cy0), (cx1, cy1), (x, y)) =
            (self.point(cx0, cy0), self.point(cx1, cy1), self.point(x, y));
        self.path.cubic_to(cx0, cy0, cx1, cy1, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The share of a layer's pixels whose colour is close to `rgb`.
    fn share(layer: &tiny_skia::Pixmap, [r, g, b]: [u8; 3]) -> f32 {
        let near = |a: u8, b: u8| a.abs_diff(b) < 40;
        let hits = layer
            .pixels()
            .iter()
            .filter(|pixel| {
                let pixel = pixel.demultiply();
                pixel.alpha() > 200
                    && near(pixel.red(), r)
                    && near(pixel.green(), g)
                    && near(pixel.blue(), b)
            })
            .count();
        hits as f32 / layer.pixels().len() as f32
    }

    #[test]
    fn lines_stack_and_the_widest_sets_the_width() {
        let one = lay_out("Hi", 40.0);
        let two = lay_out("Hi\nthere", 40.0);
        assert!(two.size[1] > one.size[1] * 1.5, "a second line adds height");
        assert!(two.size[0] > one.size[0], "the longer line sets the width");
        let pad = 40.0 * PADDING * 2.0;
        assert_eq!(
            lay_out("", 40.0).size[0],
            pad,
            "nothing typed is all padding"
        );
    }

    #[test]
    fn letters_fill_in_the_ink_and_a_background_fills_the_block() {
        let red = [235, 64, 52];
        let mut plain = tiny_skia::Pixmap::new(200, 80).unwrap();
        assert!(draw(
            &mut plain,
            "Hello",
            40.0,
            red,
            false,
            tiny_skia::Transform::identity()
        ));
        let letters = share(&plain, red);
        assert!(letters > 0.02, "letters show, got {letters}");

        let mut backed = tiny_skia::Pixmap::new(200, 80).unwrap();
        draw(
            &mut backed,
            "Hello",
            40.0,
            red,
            true,
            tiny_skia::Transform::identity(),
        );
        assert!(share(&backed, red) > letters * 3.0, "the box is red");
        assert!(
            share(&backed, [255, 255, 255]) > 0.02,
            "white letters on red"
        );
    }

    #[test]
    fn spaces_and_letters_inter_lacks_draw_nothing() {
        let mut layer = tiny_skia::Pixmap::new(100, 60).unwrap();
        let place = tiny_skia::Transform::identity();
        assert!(!draw(&mut layer, "   ", 30.0, [0, 0, 0], false, place));
        assert!(!draw(
            &mut layer,
            "\u{1F600}",
            30.0,
            [0, 0, 0],
            false,
            place
        ));
        assert!(layer.pixels().iter().all(|pixel| pixel.alpha() == 0));
    }

    #[test]
    fn light_inks_take_black_letters_and_dark_ones_white() {
        assert_eq!(on_ink([250, 204, 21]), [17, 17, 17]);
        assert_eq!(on_ink([255, 255, 255]), [17, 17, 17]);
        assert_eq!(on_ink([59, 130, 246]), [255, 255, 255]);
        assert_eq!(on_ink([17, 17, 17]), [255, 255, 255]);
    }
}
