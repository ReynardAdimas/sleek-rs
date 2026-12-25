# sleek-rs

**A `no_std`-first UI framework for microcontrollers, written in Rust.**

`sleek-rs` aims to make small, responsive graphical interfaces practical on
resource-constrained devices while keeping Rust's safety and tooling. It is
built around a hardware-independent core, so the same UI code can run in a
desktop simulator during development and on a physical board in production.

> **Status:** Pre-alpha. The interactive Display settings demo renders through a
> 16-line band buffer with dirty-region flushing, and the bare-metal probe builds
> with no allocator. The API and package layout may change.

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

## Current scope

The project includes a complete scrollable **Display settings menu** on a
240×240 RGB565 display, rendered through a 16-line band buffer, running in a
desktop simulator and compiling for Cortex-M.

The demo is built from four widgets:

- `Label`
- `Button`
- `Menu` / `List`
- `Slider`

It has eight adjustable display settings and a Reset button. Encoder rotation
moves focus or edits a value, Select activates or toggles edit mode, and Back
leaves edit mode.

### Implemented features

- **Core** — integer geometry, RGB565 color, normalized input events, display
  traits, `no_std`, and no heap allocation
- **Rendering** — clipped rectangles and borders, one static ASCII bitmap font,
  and a caller-owned 240×16 band buffer
- **UI layer** — simple row/column layout, a compile-time theme, focus handling,
  widget states, and the four widgets above
- **Redraw** — event-driven updates with fixed-capacity dirty regions and
  partial display flushing
- **Simulator** — desktop window backed by virtual RGB565 GRAM, keyboard input
  mapping, flush recording, and headless snapshots
- **Verification** — unit and snapshot tests, a `thumbv6m-none-eabi` build, a
  bare-metal size probe, and a flash/RAM budget report

See [docs/getting-started.md](docs/getting-started.md) for setup, examples,
workspace structure, and bare-metal build instructions.

### Not currently implemented

- `.ui` / CSS-like markup, procedural macros, or hot reload
- Figma import or design-token synchronization
- Hardware drivers, DMA, timing, or stack validation
- Touch, gestures, animations, or transitions
- Text wrapping, Unicode shaping, or multiple fonts
- Anti-aliasing, alpha blending, rounded primitives, vectors, or images
- Async runtimes, RTOS integration, retained widget trees, or accessibility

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
├── examples/
│   ├── README.md         # Example index and commands
│   └── menu-demo/        # Complete Display settings application
├── crates/
│   ├── sleek-core/       # no_std: geometry, events, layout, rendering
│   ├── sleek-widgets/    # no_std: label, button, menu/list, slider
│   ├── sleek-sim/        # std, host-only: virtual panel, window, snapshots
│   └── sleek-demo/       # no_std: demo state and view, reused by the probe
├── docs/
│   └── getting-started.md
├── firmware/
│   └── size-probe/       # Standalone Cortex-M0+ link and size probe
└── Cargo.toml            # Workspace manifest and shared lints/profile
```

The bare-metal probe is excluded from the host workspace so normal host builds
do not compile Cortex-M assembly. `sleek-core`, `sleek-widgets`, and `sleek-demo`
do not depend on the simulator, a board crate, or an operating system.

## Development without hardware

Hardware is not required for core development:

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

```sh
cargo check --workspace
cargo test --workspace --all-features
```

### Run the Display settings demo

Example sources and commands are indexed in [examples/README.md](examples/README.md).

Open the complete 240×240 settings application with dirty-region rendering in a
desktop window:

```sh
cargo run -p sleek-menu-demo
```

Controls:

| Input | Action |
|---|---|
| Up / Left | Move focus up, or decrease the value while editing |
| Down / Right | Move focus down, or increase the value while editing |
| Enter / Space | Enter or leave slider edit mode, or activate Reset |
| Escape | Leave slider edit mode; no effect at the root |
| Window close button | Exit the demo |

The list scrolls to keep the focused row visible. Reset restores all eight
settings without changing the current focus or scroll position.

Use a larger nearest-neighbor window scale if needed:

```sh
cargo run -p sleek-menu-demo -- --scale 4
```

Render the initial screen without opening a window or enabling window
dependencies:

```sh
cargo run -p sleek-menu-demo --no-default-features -- \
  --headless target/settings-demo.ppm
```

The headless command writes a binary PPM image and also runs with default
features enabled.

### Bare-metal build and size probe

The core crates cross-compile for the Cortex-M0+ baseline target:

```sh
rustup target add thumbv6m-none-eabi
cargo check -p sleek-core -p sleek-widgets -p sleek-demo \
  --target thumbv6m-none-eabi
```

Build and measure the standalone linked probe:

```sh
cd firmware/size-probe
cargo build --release
size target/thumbv6m-none-eabi/release/sleek-size-probe
```

Current measurements: **9,172 bytes flash**, **0 bytes static `.data + .bss`
RAM**, and no allocation symbols. The separate 7,680-byte band buffer is
caller-owned stack storage. See the [full size-probe
report](firmware/size-probe/REPORT.md) and [build
instructions](firmware/size-probe/README.md).

## Future work

Planned additions include a host-side `.ui` + CSS-like compiler that generates
Rust, a one-way Figma importer aimed at the same format, and hardware support
when a board is chosen. The current design keeps these paths open through
data-driven styles and a pure view of application state.

## Contributing

Contributions, issue reports, and design feedback are welcome. For substantial
changes, please open an issue to discuss the approach before submitting a pull
request.

Before submitting a change, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Keep the core crates free of `std` and heap assumptions, preserve the crate
dependency boundaries, and include tests for changes to layout, rendering, or
input handling.

## Third-party notices

The bundled ASCII font's attribution and license are recorded in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## License

Licensed under the [MIT License](LICENSE).
