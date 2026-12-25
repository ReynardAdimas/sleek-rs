//! Band-buffered RGB565 rendering.

use core::fmt;

use crate::{Display, Rect, Rgb565};

/// Errors produced while constructing or running a band renderer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderError<E> {
    InvalidDisplaySize,
    InvalidBandBuffer,
    Display(E),
}

impl<E: fmt::Display> fmt::Display for RenderError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDisplaySize => formatter.write_str("display dimensions must be non-zero"),
            Self::InvalidBandBuffer => formatter
                .write_str("band buffer length must be a non-zero multiple of display width"),
            Self::Display(error) => write!(formatter, "display flush failed: {error}"),
        }
    }
}

impl<E: core::error::Error + 'static> core::error::Error for RenderError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Display(error) => Some(error),
            _ => None,
        }
    }
}

/// A canvas covering one display band.
///
/// Drawing coordinates are always absolute screen coordinates. The canvas
/// clips operations to its band and any nested clip rectangle.
pub struct Canvas<'a> {
    pixels: &'a mut [Rgb565],
    band: Rect,
    clip: Option<Rect>,
}

impl<'a> Canvas<'a> {
    fn new(pixels: &'a mut [Rgb565], band: Rect, screen: Rect) -> Self {
        Self {
            pixels,
            band,
            clip: Some(screen),
        }
    }

    /// Fills the current clip rectangle.
    pub fn clear(&mut self, color: Rgb565) {
        if let Some(clip) = self.clip {
            self.fill_rect(clip, color);
        }
    }

    /// Fills a rectangle, clipped to the current canvas and band.
    pub fn fill_rect(&mut self, rect: Rect, color: Rgb565) {
        let Some(clip) = self.clip else {
            return;
        };
        let Some(area) = rect
            .intersection(clip)
            .and_then(|rect| rect.intersection(self.band))
        else {
            return;
        };

        let width = area.size.width as usize;
        let height = area.size.height as usize;
        let x = (area.left() - self.band.left()) as usize;
        let y = (area.top() - self.band.top()) as usize;
        let stride = self.band.size.width as usize;

        for row in 0..height {
            let start = (y + row) * stride + x;
            self.pixels[start..start + width].fill(color);
        }
    }

    /// Restricts drawing to the intersection of the current clip and `rect`.
    pub fn with_clip(&mut self, rect: Rect, draw: impl FnOnce(&mut Canvas<'_>)) {
        let clip = self.clip.and_then(|current| current.intersection(rect));
        let mut clipped = Canvas {
            pixels: &mut self.pixels[..],
            band: self.band,
            clip,
        };
        draw(&mut clipped);
    }
}

/// Renders a display using a caller-owned band buffer.
///
/// The full scene closure runs once per band. Each invocation only retains the
/// pixels for the current band before that band is flushed to the display.
pub struct BandRenderer<'a, D> {
    display: D,
    band: &'a mut [Rgb565],
    size: crate::Size,
    band_height: u32,
}

impl<'a, D: Display> BandRenderer<'a, D> {
    /// Creates a renderer. The buffer length must be a non-zero multiple of the
    /// display width; that multiple determines the band height.
    pub fn new(display: D, band: &'a mut [Rgb565]) -> Result<Self, RenderError<D::Error>> {
        let size = display.size();
        if size.is_empty() {
            return Err(RenderError::InvalidDisplaySize);
        }

        let width = size.width as usize;
        if band.is_empty() || band.len() % width != 0 {
            return Err(RenderError::InvalidBandBuffer);
        }

        let band_height =
            u32::try_from(band.len() / width).map_err(|_| RenderError::InvalidBandBuffer)?;
        Ok(Self {
            display,
            band,
            size,
            band_height,
        })
    }

    /// Renders and flushes the complete display.
    pub fn render(
        &mut self,
        draw: impl FnMut(&mut Canvas<'_>),
    ) -> Result<(), RenderError<D::Error>> {
        self.render_dirty(
            &crate::Damage::full(Rect::new(crate::Point::ZERO, self.size)),
            draw,
        )
    }

    /// Renders only bands intersecting `damage` and flushes only the dirty
    /// sub-rectangles within those bands.
    pub fn render_dirty(
        &mut self,
        damage: &crate::Damage,
        mut draw: impl FnMut(&mut Canvas<'_>),
    ) -> Result<(), RenderError<D::Error>> {
        if damage.is_empty() {
            return Ok(());
        }

        let size = self.size;
        let width = size.width as usize;
        let screen = Rect::new(crate::Point::ZERO, size);
        let mut top = 0;

        while top < size.height {
            let height = self.band_height.min(size.height - top);
            let band_rect = Rect::from_xywh(0, top as i32, size.width, height);
            let intersects = damage
                .rects()
                .iter()
                .any(|rect| band_rect.intersection(*rect).is_some());
            if !intersects {
                top += height;
                continue;
            }

            let used = width * height as usize;
            self.band[..used].fill(Rgb565::BLACK);

            {
                let mut canvas = Canvas::new(&mut self.band[..used], band_rect, screen);
                draw(&mut canvas);
            }

            for dirty in damage.rects() {
                let Some(area) = band_rect.intersection(*dirty) else {
                    continue;
                };
                let x = (area.left() - band_rect.left()) as usize;
                let y = (area.top() - band_rect.top()) as usize;
                let start = y * width + x;
                self.display
                    .flush(area, &self.band[start..used], width)
                    .map_err(RenderError::Display)?;
            }
            top += height;
        }

        Ok(())
    }

    #[must_use]
    pub const fn display(&self) -> &D {
        &self.display
    }

    #[must_use]
    pub const fn display_mut(&mut self) -> &mut D {
        &mut self.display
    }

    /// Returns the display backend after rendering.
    #[must_use]
    pub fn into_display(self) -> D {
        self.display
    }
}
