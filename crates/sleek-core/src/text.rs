//! Single-line bitmap text measurement and drawing.

use core::fmt;

use crate::{Canvas, Point, Rect, Rgb565, Size};

static FONT_GLYPHS: [[u8; 8]; 128] = font8x8::legacy::BASIC_LEGACY;

/// A monospace ASCII bitmap font.
pub struct BitmapFont {
    glyphs: &'static [[u8; 8]; 128],
}

impl BitmapFont {
    #[must_use]
    pub const fn width(&self) -> u32 {
        8
    }

    #[must_use]
    pub const fn height(&self) -> u32 {
        8
    }

    #[must_use]
    pub const fn line_height(&self) -> u32 {
        self.height()
    }

    /// Returns one glyph. Printable ASCII is supported directly; control
    /// characters use the font's blank glyphs and non-ASCII characters use `?`.
    #[must_use]
    pub fn glyph(&self, character: char) -> &'static [u8; 8] {
        let index = if character.is_ascii() {
            character as usize
        } else {
            '?' as usize
        };
        &self.glyphs[index]
    }

    /// Measures a single line without wrapping.
    #[must_use]
    pub fn measure(&self, text: &str) -> Size {
        let characters = text.chars().count();
        let count = u32::try_from(characters).unwrap_or(u32::MAX);
        Size::new(
            count.saturating_mul(self.width()),
            if characters == 0 { 0 } else { self.height() },
        )
    }
}

impl fmt::Debug for BitmapFont {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("BitmapFont")
            .field("width", &self.width())
            .field("height", &self.height())
            .finish_non_exhaustive()
    }
}

/// The bundled 8×8 ASCII font from the MIT-licensed `font8x8` crate.
pub static FONT_8X8: BitmapFont = BitmapFont {
    glyphs: &FONT_GLYPHS,
};

/// Color and font used to draw text.
#[derive(Clone, Copy, Debug)]
pub struct TextStyle {
    pub font: &'static BitmapFont,
    pub color: Rgb565,
}

impl TextStyle {
    #[must_use]
    pub const fn new(font: &'static BitmapFont, color: Rgb565) -> Self {
        Self { font, color }
    }

    #[must_use]
    pub fn measure(self, text: &str) -> Size {
        self.font.measure(text)
    }
}

impl Default for TextStyle {
    fn default() -> Self {
        Self::new(&FONT_8X8, Rgb565::WHITE)
    }
}

/// Horizontal alignment of text within a rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
}

impl Canvas<'_> {
    /// Draws one line with its top-left corner at `position`.
    ///
    /// Returns the unclipped text bounds. Glyphs are clipped by the active
    /// canvas and band like any other drawing operation.
    pub fn draw_text(&mut self, position: Point, text: &str, style: TextStyle) -> Rect {
        let size = style.measure(text);

        for (index, character) in text.chars().enumerate() {
            let glyph = style.font.glyph(character);
            let index = i32::try_from(index).unwrap_or(i32::MAX);
            let glyph_x = position
                .x
                .saturating_add(index.saturating_mul(style.font.width() as i32));

            for (row, bits) in glyph.iter().copied().enumerate() {
                for column in 0..8u8 {
                    if bits & (1 << column) != 0 {
                        self.fill_rect(
                            Rect::from_xywh(
                                glyph_x.saturating_add(i32::from(column)),
                                position.y.saturating_add(row as i32),
                                1,
                                1,
                            ),
                            style.color,
                        );
                    }
                }
            }
        }

        Rect::new(position, size)
    }

    /// Draws one line horizontally aligned and vertically centered in `area`.
    ///
    /// If the text is wider than `area`, it starts at the area's left edge and
    /// is clipped by the active canvas.
    pub fn draw_text_aligned(
        &mut self,
        area: Rect,
        text: &str,
        align: TextAlign,
        style: TextStyle,
    ) -> Rect {
        let size = style.measure(text);
        let x = match align {
            TextAlign::Left => area.left(),
            TextAlign::Center => area
                .left()
                .saturating_add((area.size.width.saturating_sub(size.width) / 2) as i32),
        };
        let y = area
            .top()
            .saturating_add((area.size.height.saturating_sub(size.height) / 2) as i32);
        self.draw_text(Point::new(x, y), text, style)
    }
}
