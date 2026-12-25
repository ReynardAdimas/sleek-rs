//! Application logic for the MVP Display settings demo.
//!
//! This `no_std`, allocation-free crate owns the demo state, input handling,
//! and view composition. Both the desktop simulator runner and the bare-metal
//! size probe reuse this crate so the MVP is exercised on the target profile.
//!
//! # Status
//!
//! M0 scaffold only. The demo contract is defined in `docs/mvp.md`; the
//! application is implemented in M4.

#![no_std]
#![forbid(unsafe_code)]

// Keep the intended dependency boundary in place during the M0 skeleton.
use sleek_core as _;
use sleek_widgets as _;
