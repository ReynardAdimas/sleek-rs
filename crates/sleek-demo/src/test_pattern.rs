//! Deterministic rendering test pattern.

use sleek_core::{Canvas, Rect, Rgb565};

pub use crate::profile::{BAND_HEIGHT, BAND_PIXELS, PANEL_SIZE};

pub const BACKGROUND: Rgb565 = Rgb565::from_rgb888(16, 20, 28);
pub const COLOR_BARS: [Rgb565; 8] = [
    Rgb565::WHITE,
    Rgb565::YELLOW,
    Rgb565::CYAN,
    Rgb565::GREEN,
    Rgb565::MAGENTA,
    Rgb565::RED,
    Rgb565::BLUE,
    Rgb565::BLACK,
];

/// Draws a deterministic pattern using filled rectangles and nested clipping.
pub fn draw(canvas: &mut Canvas<'_>) {
    canvas.clear(BACKGROUND);

    for (index, color) in COLOR_BARS.iter().copied().enumerate() {
        canvas.fill_rect(Rect::from_xywh(index as i32 * 30, 0, 30, 64), color);
    }

    canvas.fill_rect(Rect::from_xywh(0, 64, 240, 4), Rgb565::WHITE);

    let panel_blue = Rgb565::from_rgb888(24, 48, 96);
    canvas.fill_rect(Rect::from_xywh(16, 84, 96, 72), panel_blue);
    canvas.with_clip(Rect::from_xywh(24, 92, 80, 56), |clipped| {
        clipped.fill_rect(Rect::from_xywh(0, 100, 240, 24), Rgb565::YELLOW);
        clipped.fill_rect(Rect::from_xywh(48, 84, 24, 88), Rgb565::MAGENTA);
    });

    // Deliberately extends past the right panel edge.
    canvas.fill_rect(Rect::from_xywh(136, 84, 128, 72), Rgb565::CYAN);
    canvas.fill_rect(Rect::from_xywh(136, 100, 40, 40), Rgb565::BLACK);

    // Deliberately extends past the left panel edge.
    canvas.fill_rect(Rect::from_xywh(-16, 176, 64, 48), Rgb565::RED);

    for index in 0..16u8 {
        let level = index * 17;
        canvas.fill_rect(
            Rect::from_xywh(i32::from(index) * 15, 224, 15, 16),
            Rgb565::from_rgb888(level, level, level),
        );
    }
}
