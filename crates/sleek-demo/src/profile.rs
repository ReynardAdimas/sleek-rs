//! Shared simulator profile.

use sleek_core::Size;

pub const PANEL_SIZE: Size = Size::new(240, 240);
pub const BAND_HEIGHT: usize = 16;
pub const BAND_PIXELS: usize = PANEL_SIZE.width as usize * BAND_HEIGHT;
