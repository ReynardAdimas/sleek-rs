# Getting started

`sleek-rs` is a `no_std`-first UI framework for small microcontroller displays.
It includes an RGB565 renderer, bitmap text, layout helpers, focus navigation,
buttons, lists, sliders, dirty-region updates, and a desktop simulator.

The project includes a complete Display settings application. It runs without
hardware and also links into a bare-metal size probe for Cortex-M0+.

> The project is pre-alpha. APIs and package layout may change before a stable
> release.

## What you can build today

- Interfaces for 240×240 RGB565 panels
- Applications using Label, Button, List, and Slider widgets
- Encoder-driven navigation with Select and Back actions
- Scrollable settings screens with stepped slider editing
- Desktop previews and deterministic headless snapshots
- Firmware-side rendering with a 7,680-byte band buffer and no allocator

The framework currently uses one bundled ASCII font and immediate-mode-style,
application-owned state. Touch, animations, markup, Figma import, and hardware
drivers are not implemented yet.

## Requirements

- Stable Rust with 2024-edition support (Rust 1.85 or newer)
- Cargo
- A desktop environment for the optional simulator window
- `thumbv6m-none-eabi` only if you want to build the bare-metal probe

Install the embedded target when needed:

```sh
rustup target add thumbv6m-none-eabi
```

## Workspace tour

```text
sleek-rs/
├── crates/
│   ├── sleek-core/       # no_std rendering, text, layout, input, damage
│   ├── sleek-widgets/    # no_std Label, Button, List, Slider
│   ├── sleek-demo/       # no_std example application state and views
│   └── sleek-sim/        # Host-only virtual panel, window, and snapshots
├── examples/
│   ├── README.md         # Example index
│   └── menu-demo/        # Complete interactive settings application
├── firmware/
│   └── size-probe/       # Standalone bare-metal link and size probe
├── docs/
│   └── getting-started.md
├── Cargo.toml
└── README.md
```

| Package | Purpose |
|---|---|
| `sleek-core` | Geometry, RGB565 color, band rendering, text, themes, layout, input events, focus, and dirty regions |
| `sleek-widgets` | Hardware-independent Label, Button, List, and Slider |
| `sleek-demo` | Application-owned settings state and view logic shared by the simulator and size probe |
| `sleek-sim` | Host-only virtual RGB565 GRAM, desktop window, keyboard bridge, recording backend, and PPM output |
| `sleek-menu-demo` | Runnable example package in `examples/menu-demo` |
| `sleek-size-probe` | Standalone bare-metal binary used to measure the linked application |

Core crates do not depend on the simulator or an operating system. The simulator
uses `std`; the core and widget crates use `no_std` and do not allocate.

## Run the demo

From the repository root:

```sh
cargo run -p sleek-menu-demo
```

Controls:

| Input | Action |
|---|---|
| Up / Left | Move focus up, or decrease the edited value |
| Down / Right | Move focus down, or increase the edited value |
| Enter / Space | Enter or leave slider edit mode, or activate Reset |
| Escape | Leave slider edit mode; no effect at the root |
| Window close button | Exit the demo |

The list scrolls to keep the focused row visible. Reset restores all settings
without changing focus or scroll position.

For a larger window:

```sh
cargo run -p sleek-menu-demo -- --scale 4
```

See [examples/README.md](../examples/README.md) for the example index.

## Generate a headless snapshot

A desktop window is not required:

```sh
cargo run -p sleek-menu-demo --no-default-features -- \
  --headless target/settings-demo.ppm
```

This writes a 240×240 binary PPM image. `--no-default-features` disables the
window dependencies. You can also use `--headless` with default features enabled.

## Build and test

```sh
cargo check --workspace
cargo test --workspace --all-features
```

Before submitting changes, run:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

## Draw your first screen

The following host-side example draws a rectangle and centered text through the
same 16-line band buffer used by the embedded renderer:

```rust
use sleek_core::{BandRenderer, Rect, Rgb565, Size, TextAlign, TextStyle};
use sleek_sim::VirtualPanel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let panel = VirtualPanel::new(Size::new(240, 240));
    let mut band = [Rgb565::BLACK; 240 * 16];
    let mut renderer = BandRenderer::new(panel, &mut band)?;

    renderer.render(|canvas| {
        canvas.clear(Rgb565::from_rgb888(12, 16, 24));
        canvas.fill_rect(
            Rect::from_xywh(8, 8, 96, 32),
            Rgb565::CYAN,
        );
        canvas.draw_text_aligned(
            Rect::from_xywh(8, 48, 224, 24),
            "HELLO SLEEK",
            TextAlign::Center,
            TextStyle::default(),
        );
    })?;

    renderer
        .into_display()
        .save_ppm("target/hello-sleek.ppm")?;
    Ok(())
}
```

`Canvas` clips drawing operations to the current band. The `Display` backend
receives completed pixel regions. On hardware, that backend will write to the
panel controller; in the simulator, it writes to a virtual GRAM buffer.

For interactive applications, keep state in your application and return damage
when events change it:

```rust,ignore
let damage = app.handle_event(Event::Rotate(1));
renderer.render_dirty(&damage, |canvas| app.draw(canvas))?;
```

`SettingsApp` in `crates/sleek-demo/src/settings.rs` is a complete example of
application-owned focus, list, slider, reset, and damage handling.

## Cross-compile the core

```sh
rustup target add thumbv6m-none-eabi
cargo check -p sleek-core -p sleek-widgets -p sleek-demo \
  --target thumbv6m-none-eabi
```

This checks the framework and demo logic without `std`.

## Build the bare-metal size probe

From the repository root:

```sh
cd firmware/size-probe
cargo build --release
size target/thumbv6m-none-eabi/release/sleek-size-probe
```

The probe is a standalone package so normal host builds do not compile Cortex-M
assembly. Its local configuration selects the target and linker script.

Current size-probe results:

| Metric | Result |
|---|---:|
| Linked flash image | 9,172 bytes |
| Static `.data + .bss` RAM | 0 bytes |
| Allocation symbols | None |
| Caller-owned band buffer | 7,680 bytes on the stack |

The generic `memory.x` is a link profile, not a selected board's memory map.
Stack usage, SPI throughput, DMA, cache behavior, power, and panel quirks require
real hardware validation.

See the [probe instructions](../firmware/size-probe/README.md) and
[size report](../firmware/size-probe/REPORT.md).

## Where to go next

- Modify labels, defaults, or interactions in
  `crates/sleek-demo/src/settings.rs`.
- Add another runnable package under `examples/`.
- Implement the `Display` trait for a display controller.
- Read [Third-party notices](../THIRD_PARTY_NOTICES.md) for bundled font
  attribution.

Planned future work includes the `.ui`/CSS-like compiler, Figma importer, and a
real hardware backend.
