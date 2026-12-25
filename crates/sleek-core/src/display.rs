use crate::{Rect, Rgb565, Size};

/// Destination for rendered RGB565 pixels.
///
/// A display backend owns panel-specific details such as controller GRAM, SPI,
/// or a desktop window. The renderer only supplies rectangular pixel updates.
pub trait Display {
    type Error;

    /// Returns the display dimensions in pixels.
    fn size(&self) -> Size;

    /// Writes one rectangle of pixels to the display.
    ///
    /// `area` is in screen coordinates. `pixels` contains rows of `area.width`
    /// pixels, with `stride` pixels between the start of consecutive source
    /// rows. The first row starts at `pixels[0]`.
    ///
    /// Implementations must validate the rectangle, stride, and source length
    /// before reading the buffer.
    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error>;
}
