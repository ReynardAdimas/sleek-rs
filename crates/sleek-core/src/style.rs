//! Plain style and theme data shared by views and widgets.

use crate::{BitmapFont, Canvas, FONT_8X8, Padding, Rect, Rgb565, TextStyle};

/// A rectangular outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BorderStyle {
    pub color: Rgb565,
    pub width: u32,
}

impl BorderStyle {
    #[must_use]
    pub const fn new(color: Rgb565, width: u32) -> Self {
        Self { color, width }
    }
}

/// A compact, `Copy` theme used by views and applications.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub background: Rgb565,
    pub surface: Rgb565,
    pub surface_alt: Rgb565,
    pub text: Rgb565,
    pub muted_text: Rgb565,
    pub accent: Rgb565,
    pub border: BorderStyle,
    pub font: &'static BitmapFont,
    pub padding: Padding,
    pub gap: u32,
}

impl Theme {
    pub const DARK: Self = Self {
        background: Rgb565::from_rgb888(12, 16, 24),
        surface: Rgb565::from_rgb888(24, 32, 44),
        surface_alt: Rgb565::from_rgb888(32, 44, 60),
        text: Rgb565::WHITE,
        muted_text: Rgb565::from_rgb888(144, 160, 176),
        accent: Rgb565::from_rgb888(64, 200, 255),
        border: BorderStyle::new(Rgb565::from_rgb888(64, 84, 104), 1),
        font: &FONT_8X8,
        padding: Padding::all(12),
        gap: 8,
    };

    #[must_use]
    pub const fn text_style(self) -> TextStyle {
        TextStyle::new(self.font, self.text)
    }

    #[must_use]
    pub const fn muted_text_style(self) -> TextStyle {
        TextStyle::new(self.font, self.muted_text)
    }

    #[must_use]
    pub const fn accent_text_style(self) -> TextStyle {
        TextStyle::new(self.font, self.accent)
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::DARK
    }
}

impl Canvas<'_> {
    /// Draws a rectangular outline using clipped filled rectangles.
    pub fn stroke_rect(&mut self, rect: Rect, border: BorderStyle) {
        if rect.is_empty() || border.width == 0 {
            return;
        }

        let width = border.width;
        let width_i32 = i32::try_from(width).unwrap_or(i32::MAX);
        self.fill_rect(
            Rect::from_xywh(rect.left(), rect.top(), rect.size.width, width),
            border.color,
        );
        self.fill_rect(
            Rect::from_xywh(
                rect.left(),
                rect.bottom().saturating_sub(width_i32),
                rect.size.width,
                width,
            ),
            border.color,
        );
        self.fill_rect(
            Rect::from_xywh(rect.left(), rect.top(), width, rect.size.height),
            border.color,
        );
        self.fill_rect(
            Rect::from_xywh(
                rect.right().saturating_sub(width_i32),
                rect.top(),
                width,
                rect.size.height,
            ),
            border.color,
        );
    }
}
