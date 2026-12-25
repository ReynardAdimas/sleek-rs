//! Display backend that records every flushed rectangle.

use sleek_core::{Display, Rect, Rgb565, Size};

use crate::{PanelError, VirtualPanel};

/// One recorded display update.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flush {
    pub area: Rect,
    pub stride: usize,
}

/// A virtual panel plus a log of display updates.
#[derive(Clone, Debug)]
pub struct RecordingPanel {
    panel: VirtualPanel,
    flushes: Vec<Flush>,
}

impl RecordingPanel {
    #[must_use]
    pub fn new(size: Size) -> Self {
        Self {
            panel: VirtualPanel::new(size),
            flushes: Vec::new(),
        }
    }

    #[must_use]
    pub const fn panel(&self) -> &VirtualPanel {
        &self.panel
    }

    #[must_use]
    pub fn panel_mut(&mut self) -> &mut VirtualPanel {
        &mut self.panel
    }

    #[must_use]
    pub fn flushes(&self) -> &[Flush] {
        &self.flushes
    }

    pub fn clear_log(&mut self) {
        self.flushes.clear();
    }

    #[must_use]
    pub fn into_panel(self) -> VirtualPanel {
        self.panel
    }
}

impl Display for RecordingPanel {
    type Error = PanelError;

    fn size(&self) -> Size {
        self.panel.size()
    }

    fn flush(&mut self, area: Rect, pixels: &[Rgb565], stride: usize) -> Result<(), Self::Error> {
        self.panel.flush(area, pixels, stride)?;
        self.flushes.push(Flush { area, stride });
        Ok(())
    }
}
