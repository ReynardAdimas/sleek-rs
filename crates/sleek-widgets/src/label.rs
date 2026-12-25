//! Single-line text label.

use sleek_core::{Canvas, Rect, TextAlign, TextStyle};

/// A label with fixed bounds and alignment.
#[derive(Clone, Copy, Debug)]
pub struct Label<'a> {
    rect: Rect,
    text: &'a str,
    align: TextAlign,
    style: TextStyle,
}

impl<'a> Label<'a> {
    #[must_use]
    pub const fn new(rect: Rect, text: &'a str, align: TextAlign, style: TextStyle) -> Self {
        Self {
            rect,
            text,
            align,
            style,
        }
    }

    pub fn draw(self, canvas: &mut Canvas<'_>) {
        canvas.with_clip(self.rect, |clipped| {
            clipped.draw_text_aligned(self.rect, self.text, self.align, self.style);
        });
    }
}
