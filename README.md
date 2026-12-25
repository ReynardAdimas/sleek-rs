# sleek-rs

**A `no_std`-first UI framework for microcontrollers, written in Rust.**

`sleek-rs` aims to make small, responsive graphical interfaces practical on
resource-constrained devices while keeping Rust's safety and tooling. It is
built around a hardware-independent core, so the same UI code can run in a
desktop simulator during development and on a physical board in production.

> **Status:** Pre-alpha, M0 complete. The repository contains the workspace
> skeleton and the confirmed MVP contract. Rendering, widgets, and the simulator
> are not implemented yet, and nothing is stable.

## Goals

- **Microcontroller-first** — `no_std` core, no heap required, static assets,
  and bounded memory use.
- **Small draw buffers** — render the display in bands and flush only the
  regions that changed, avoiding the need for a full framebuffer in RAM.
- **Hardware-independent** — displays and input devices sit behind small traits,
  so the simulator and real boards share the same UI code.
- **Straightforward API** — plain Rust with an immediate-mode style. No custom
  UI language, code generator, or macro-heavy layer is required to get started.
- **Testable by design** — deterministic rendering, headless snapshot tests, and
  unit tests for layout and input handling.

## MVP scope

The first milestone is one complete vertical slice: a scrollable **Display
settings menu** on a 240×240 RGB565 display, rendered through a 16-line band
buffer, running in a desktop simulator and compiling for Cortex-M.

The MVP is built from four widgets:

- `Label`
- `Button`
- `Menu` / `List`
- `Slider`

The demo has eight adjustable display settings and a Reset button. Encoder
rotation moves focus or edits a value, Select activates or toggles edit mode, and
Back leaves edit mode.

### MVP features

- **Core** — integer geometry, RGB565 color, normalized input events, display
  traits, `no_std`, and no heap allocation
- **Rendering** — clipped rectangles and borders, one static ASCII bitmap font,
  and a caller-owned 240×16 band buffer
- **UI layer** — simple row/column layout, a compile-time theme, focus handling,
  widget states, and the four widgets above
- **Redraw** — event-driven redraws with dirty-region flushing in the final MVP
  milestone
- **Simulator** — desktop window backed by a virtual RGB565 GRAM, keyboard input
  mapping, and headless snapshots
- **Verification** — unit and snapshot tests, a `thumbv6m-none-eabi` build, a
  bare-metal size probe, and a flash/RAM budget report

See [docs/mvp.md](docs/mvp.md) for the full contract, budgets, demo behavior, and
exit criteria.

### Not part of the MVP

- `.ui` / CSS-like markup, procedural macros, or hot reload
- Figma import or design-token synchronization
- Hardware drivers, DMA, timing, or stack validation
- Touch, gestures, animations, or transitions
- Text wrapping, Unicode shaping, or multiple fonts
- Anti-aliasing, alpha blending, rounded primitives, vectors, or images
- Async runtimes, RTOS integration, retained widget trees, or accessibility

## Milestones

- [x] **M0** — Contract, workspace skeleton, and documentation
- [ ] **M1** — RGB565 band renderer and desktop simulator
- [ ] **M2** — Static bitmap text, theme, and layout foundations
- [ ] **M3** — Input events, focus navigation, and Button
- [ ] **M4** — Scrollable List, Slider, and the complete settings demo
- [ ] **M5** — Partial redraw, bare-metal size probe, and MVP release gate

After the MVP, the planned authoring path is a host-side `.ui` + CSS-like
compiler that generates Rust, followed by a one-way Figma importer aimed at the
same format. Hardware support follows when a board is chosen. The MVP keeps
these paths open by using data-driven styles and a pure view of application
state.

## Design overview

The framework separates application logic, rendering, and platform integration:

1. The application owns its state.
2. An input event updates that state and focus.
3. The view describes the current UI using widgets.
4. Widgets emit clipped draw operations into a small band buffer.
5. The renderer produces RGB565 pixels and flushes completed regions to the
   display backend.

The simulator implements the same display and input boundaries as a real board.
Its virtual panel stores the full image, while UI code only gets a small band
buffer — matching the memory constraints of the target hardware.

## Workspace layout

```text
sleek-rs/
├── apps/
│   └── menu-demo/      # Host simulator runner (placeholder until M4)
├── crates/
│   ├── sleek-core/     # no_std: geometry, events, layout, rendering
│   ├── sleek-widgets/  # no_std: label, button, menu/list, slider
│   ├── sleek-sim/      # std, host-only: virtual panel, window, snapshots
│   └── sleek-demo/     # no_std: demo state and view, reused by the size probe
├── docs/
│   └── mvp.md          # MVP contract and milestone exit criteria
└── Cargo.toml          # Workspace manifest and shared lints/profile
```

The bare-metal `firmware/size-probe` crate is added in M5. `sleek-core`,
`sleek-widgets`, and `sleek-demo` do not depend on the simulator, a board crate,
or an operating system.

## Development without hardware

Hardware is not required to develop or test the MVP:

- **Desktop simulator** — the primary development loop. It presents the virtual
  panel in a window and maps keyboard input to encoder and button events.
- **Headless snapshots** — render deterministic frames and compare pixel output
  in tests.
- **Cross-compilation and size probe** — compile the core for a bare-metal
  target and measure a linked demo before a board is available.

A physical board is still required to validate real display timing, DMA and
cache behavior, interrupt latency, stack usage, power, and panel-specific
quirks.

## Getting started

### Requirements

- Stable Rust with support for the 2024 edition (Rust 1.85 or newer)
- Cargo

### Build and test

The workspace currently contains scaffolds only, so there is no UI to run yet:

```sh
cargo check --workspace
cargo test --workspace
```

Simulator and demo commands will be documented here as soon as runnable
milestones land.

## Contributing

Contributions, issue reports, and design feedback are welcome. For substantial
changes, please open an issue to discuss the approach before submitting a pull
request.

Before submitting a change, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
```

Keep the core crates free of `std` and heap assumptions, preserve the crate
dependency boundaries, and include tests for changes to layout, rendering, or
input handling.

## License

Licensed under the [MIT License](LICENSE).
