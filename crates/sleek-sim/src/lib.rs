//! Host-side simulator support for `sleek-rs`.
//!
//! [`VirtualPanel`] provides a full RGB565 framebuffer representing display
//! controller GRAM. UI code still renders through the same small band buffer as
//! a hardware target. The optional `window` feature adds a desktop presenter.

#![forbid(unsafe_code)]

mod panel;
mod recording;

#[cfg(feature = "window")]
mod window;

pub use panel::{PanelError, VirtualPanel};
pub use recording::{Flush, RecordingPanel};

#[cfg(feature = "window")]
pub use minifb::Scale;

#[cfg(feature = "window")]
pub use window::SimulatorWindow;
