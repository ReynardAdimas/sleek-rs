//! Standard widgets for `sleek-rs`.
//!
//! The MVP provides `Label`, `Button`, `Menu`/`List`, and `Slider`. Widgets are
//! hardware-independent and depend only on `sleek-core`.
//!
//! # Status
//!
//! M0 scaffold only. Widgets arrive in M2 through M4.

#![no_std]
#![forbid(unsafe_code)]

// Keep the intended dependency boundary in place during the M0 skeleton.
use sleek_core as _;
