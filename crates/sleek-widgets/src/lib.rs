//! Standard widgets for `sleek-rs`.
//!
//! The widget set includes `Label`, `Button`, `Menu`/`List`, and `Slider`.
//! Widgets are hardware-independent and depend only on `sleek-core`.

#![no_std]
#![forbid(unsafe_code)]

mod button;
mod label;
mod list;
mod slider;

pub use button::{Button, ButtonResponse, ButtonState, ButtonVisualState};
pub use label::Label;
pub use list::{ListChange, ListGeometry, ListState};
pub use slider::{Slider, SliderResponse, SliderState, SliderVisualState};
