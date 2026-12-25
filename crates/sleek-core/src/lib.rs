//! Hardware-independent core for `sleek-rs`.
//!
//! This crate is the `no_std`, allocation-free foundation of the framework. It
//! will hold geometry, color, input events, display traits, layout helpers, and
//! the RGB565 band renderer. It must not depend on the simulator, a board
//! support crate, or an operating system.
//!
//! # Status
//!
//! M0 scaffold only. The MVP contract and milestones live in
//! `docs/mvp.md` at the repository root.

#![no_std]
#![forbid(unsafe_code)]
