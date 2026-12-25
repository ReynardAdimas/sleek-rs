//! In-memory display controller used by the simulator.

use std::{fmt, fs, io, path::Path};

use sleek_core::{Display, Rect, Rgb565, Size};

/// Errors returned when a flush does not match the panel contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PanelError {
    OutOfBounds,
    InvalidStride,
    BufferTooSmall { required: usize, actual: usize },
    SizeOverflow,
}

impl fmt::Display for PanelError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds => formatter.write_str("flush rectangle is outside the panel"),
            Self::InvalidStride => {
                formatter.write_str("flush stride is smaller than the rectangle width")
            }
            Self::BufferTooSmall { required, actual } => write!(
                formatter,
                "flush buffer is too small: requires {required} pixels, got {actual}"
            ),
            Self::SizeOverflow => formatter.write_str("flush dimensions overflow address space"),
        }
    }
}

impl std::error::Error for PanelError {}

/// A full RGB565 framebuffer representing display-controller GRAM.
///
/// The band renderer never owns this buffer. It only receives short-lived
/// slices through [`Display::flush`], just as a hardware driver would.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VirtualPanel {
    size: Size,
    pixels: Vec<Rgb565>,
}

impl VirtualPanel {
    #[must_use]
    pub fn new(size: Size) -> Self {
        assert!(!size.is_empty(), "panel dimensions must be non-zero");
        let len = (size.width as usize)
            .checked_mul(size.height as usize)
            .expect("panel dimensions overflow address space");
        Self {
            size,
            pixels: vec![Rgb565::BLACK; len],
        }
    }

    #[must_use]
    pub const fn size(&self) -> Size {
        self.size
    }

    #[must_use]
    pub fn pixels(&self) -> &[Rgb565] {
        &self.pixels
    }

    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<Rgb565> {
        if x >= self.size.width || y >= self.size.height {
            return None;
        }
        self.pixels
            .get(y as usize * self.size.width as usize + x as usize)
            .copied()
    }

    pub fn clear(&mut self, color: Rgb565) {
        self.pixels.fill(color);
    }

    /// Returns the panel as packed RGB888 bytes in row-major order.
    #[must_use]
    pub fn to_rgb888(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.pixels.len() * 3);
        for pixel in &self.pixels {
            let (red, green, blue) = pixel.to_rgb888();
            bytes.extend_from_slice(&[red, green, blue]);
        }
        bytes
    }

    /// Encodes the panel as a binary PPM (P6) image.
    #[must_use]
    pub fn to_ppm(&self) -> Vec<u8> {
        let header = format!("P6\n{} {}\n255\n", self.size.width, self.size.height);
        let mut image = Vec::with_capacity(header.len() + self.pixels.len() * 3);
        image.extend_from_slice(header.as_bytes());
        image.extend_from_slice(&self.to_rgb888());
        image
    }

    /// Writes the panel as a binary PPM image.
    pub fn save_ppm(&self, path: impl AsRef<Path>) -> io::Result<()> {
        fs::write(path, self.to_ppm())
    }

    fn validate_flush(
        &self,
        area: Rect,
        pixels: &[Rgb565],
        stride: usize,
    ) -> Result<(), PanelError> {
        let width = area.size.width as usize;
        let height = area.size.height as usize;
        let right = area.origin.x as i64 + area.size.width as i64;
        let bottom = area.origin.y as i64 + area.size.height as i64;

        if area.origin.x < 0
            || area.origin.y < 0
            || right > i64::from(self.size.width)
            || bottom > i64::from(self.size.height)
        {
            return Err(PanelError::OutOfBounds);
        }
        if stride < width {
            return Err(PanelError::InvalidStride);
        }

        let required = if height == 0 {
            0
        } else {
            stride
                .checked_mul(height - 1)
                .and_then(|offset| offset.checked_add(width))
                .ok_or(PanelError::SizeOverflow)?
        };
        if pixels.len() < required {
            return Err(PanelError::BufferTooSmall {
                required,
                actual: pixels.len(),
            });
        }

        Ok(())
    }
}

impl Display for VirtualPanel {
    type Error = PanelError;

    fn size(&self) -> Size {
        self.size
    }

    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error> {
        self.validate_flush(area, pixels, stride)?;

        let width = area.size.width as usize;
        let height = area.size.height as usize;
        let destination_x = area.origin.x as usize;
        let destination_y = area.origin.y as usize;
        let panel_width = self.size.width as usize;

        for row in 0..height {
            let source_start = row * stride;
            let destination_start = (destination_y + row) * panel_width + destination_x;
            self.pixels[destination_start..destination_start + width]
                .copy_from_slice(&pixels[source_start..source_start + width]);
        }

        Ok(())
    }
}
