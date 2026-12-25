//! Hardware-independent core for `sleek-rs`.
//!
//! This crate is the `no_std`, allocation-free foundation of the framework. It
//! provides integer geometry, RGB565 color, display traits, band-buffered
//! rendering, bitmap text, and small layout helpers.

#![no_std]
#![forbid(unsafe_code)]

pub mod color;
pub mod damage;
pub mod display;
pub mod focus;
pub mod geometry;
pub mod input;
pub mod layout;
pub mod render;
pub mod style;
pub mod text;

pub use color::Rgb565;
pub use damage::{DAMAGE_CAPACITY, Damage};
pub use display::Display;
pub use focus::Focus;
pub use geometry::{Point, Rect, Size};
pub use input::Event;
pub use layout::{Direction, LinearLayout, Padding};
pub use render::{BandRenderer, Canvas, RenderError};
pub use style::{BorderStyle, Theme};
pub use text::{BitmapFont, FONT_8X8, TextAlign, TextStyle};
