//! Host-side simulator support for `sleek-rs`.
//!
//! This crate is the only part of the MVP that uses `std`. It will provide a
//! virtual RGB565 panel with controller-style GRAM, a desktop window backend,
//! keyboard-to-event mapping, and headless snapshots for tests.
//!
//! The simulator is never linked into firmware.
//!
//! # Status
//!
//! M0 scaffold only. The simulator backend arrives in M1.

#![forbid(unsafe_code)]

// Keep the intended dependency boundary in place during the M0 skeleton.
use sleek_core as _;
