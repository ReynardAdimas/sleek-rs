# MVP plan — v0.1

**Status:** M0 complete. M1 is the next milestone.

This document is the working contract for the first `sleek-rs` release. Scope
changes should update this file and the README roadmap together.

## 1. MVP statement

> A scrollable **Display settings menu** running in a desktop simulator, built
> from `Label`, `Button`, `Menu/List`, and `Slider`, rendering through a 16-line
> RGB565 band buffer on a 240×240 virtual panel, using `no_std` and no heap. The
> same demo links into a bare-metal size probe.

The point of the MVP is to prove one complete vertical slice: input to state to
rendering to display output, under embedded memory constraints, without
requiring hardware.

## 2. Reference profile and budgets

| Property | MVP contract |
|---|---|
| Display | 240×240 pixels, RGB565 |
| Band buffer | 240×16 pixels = 3,840 pixels = **7,680 bytes** |
| Reference target | `thumbv6m-none-eabi` (Cortex-M0+ baseline, no FPU) |
| Core runtime | `no_std`, no allocator, no floating point in geometry/rendering |
| Safety | No `unsafe` in framework, demo, or simulator code |
| Public API stability | Unstable until after the MVP |

Release gates for the linked bare-metal probe in M5:

| Budget | Limit | Measurement |
|---|---:|---|
| Heap | 0 bytes | No allocator; no allocation symbols in the linked probe |
| Band buffer | 7,680 bytes | Caller-owned; 240 × 16 × 2 bytes |
| Static RAM | ≤ 4 KiB | `.data + .bss` outside the caller-owned band buffer |
| Flash | ≤ 128 KiB | Total load image of the release probe with one font |

The release profile in the workspace root uses `opt-level = "s"`, LTO, one codegen
unit, and aborting panics to make the size measurement meaningful and stable.

Stack depth is **not** gated by the MVP. The design avoids recursion and large
temporary stack arrays, but real stack high-water marks require hardware and
belong to the first board port. Budgets may be revised in M5, but only with
recorded measurements in the milestone report.

## 3. Demo contract

### Screen

One screen titled **Display**:

- Header/title area
- A hint line for encoder controls
- A scrollable list containing:
  1. Brightness — default 70
  2. Contrast — default 50
  3. Saturation — default 50
  4. Sharpness — default 50
  5. Backlight — default 80
  6. Gamma — default 50
  7. Tint — default 50
  8. Color Temperature — default 50
  9. **Reset defaults** button row
- Slider values range from 0 to 100 in steps of 5.
- The list viewport is shorter than the full list, so scrolling is required to
  reach the last rows.
- Initial state: focus on Brightness, scroll offset at the top.

The UI uses the single bundled ASCII bitmap font. Row labels, values, Title, and
hint text must fit without wrapping.

### Input events

The MVP input vocabulary is:

- `Rotate(delta)` — signed encoder detent delta; positive moves down/increases
- `SelectPress` and `SelectRelease`
- `Back` — back button press

There is no tick/time event in the MVP; there are no animations or time-based
redraws.

Simulator keyboard mapping:

| Key | Event |
|---|---|
| Up / Left | Rotate(-1) |
| Down / Right | Rotate(+1) |
| Enter / Space press | SelectPress |
| Enter / Space release | SelectRelease |
| Esc | Back |

### Focus and interaction

- Focus starts on the first row and clamps at the top and bottom; it does not
  wrap.
- Moving focus scrolls the minimum amount needed to keep the focused row fully
  visible.
- When a slider row is not being edited, rotating moves focus.
- `SelectRelease` while a slider row is focused enters edit mode.
- While editing a slider:
  - Rotating changes the value by 5 per detent, clamped to 0–100.
  - `SelectRelease` or `Back` exits edit mode and keeps the current value.
  - Rotating never moves focus while editing.
- Select press shows a pressed visual; activation or mode changes happen once on
  release while the row is still focused.
- The Reset rows resets all eight sliders to their defaults when activated; focus
  and scroll position do not jump.
- There is no second screen and no exit behavior for `Back` at the root.

### Redraw contract

M1–M4 may repaint the whole screen on each handled event. M5 adds damage
tracking with these minimum requirements:

- Moving focus marks the old and new row rectangles dirty.
- Changing a slider or entering/leaving edit mode marks that row dirty.
- Press/release visual changes mark the affected row dirty.
- Scrolling or resetting marks the list viewport dirty.
- Full-screen redraw remains the fallback for initial draw or unknown state.

The simulator display backend records flushed rectangles so tests can verify
partial redraw behavior.

## 4. Architecture and dependency rules

```text
apps/menu-demo         std host binary (simulator runner)
  ├── sleek-demo       no_std app state + view logic
  │     ├── sleek-widgets
  │     │     └── sleek-core
  │     └── sleek-core
  └── sleek-sim        std host-only simulator backend
        └── sleek-core

firmware/size-probe   no_std linked probe (added in M5)
  ├── sleek-demo
  ├── sleek-widgets
  └── sleek-core
```

| Path | Package | Target | Responsibility | Status |
|---|---|---|---|---|
| `crates/sleek-core` | `sleek-core` | `no_std` | Geometry, color, events, display/input traits, layout, RGB565 band renderer | M0 skeleton |
| `crates/sleek-widgets` | `sleek-widgets` | `no_std` | Label, Button, Menu/List, Slider | M0 skeleton |
| `crates/sleek-demo` | `sleek-demo` | `no_std` | Demo state, event handling, view composition | M0 skeleton |
| `crates/sleek-sim` | `sleek-sim` | Host `std` | Virtual RGB565 panel/GRAM, window, key mapping, snapshots | M0 skeleton |
| `apps/menu-demo` | `sleek-menu-demo` | Host `std` | Binary that runs the demo in the simulator | M0 placeholder |
| `firmware/size-probe` | TBD | Bare-metal `no_std` | Reuses `sleek-demo` with a fake backend to link and measure the MVP | Planned for M5 |

Rules:

- `sleek-core` and `sleek-widgets` must not depend on `std`, `alloc`, the
  simulator, a board crate, or an operating system.
- `sleek-sim` is host-only and is never linked into firmware.
- `sleek-demo` owns application state and depends only on `no_std` framework
  crates. It is reused by both the simulator runner and the size probe.
- The core uses an immediate-mode-style API: the application owns state, and the
  view is a function of that state. There is no retained widget tree in the MVP.
- Widgets draw into caller-provided render targets and never allocate. The band
  buffer is owned by the caller, not hidden inside a global.
- Input hardware and display controllers stay behind backend boundaries. Widgets
  know nothing about SPI, GPIO, encoders, or windows.
- Board-specific code will live in a separate crate when hardware is selected;
  it is not part of the MVP.

## 5. Milestones

### M0 — Contract and workspace skeleton (complete)

- [x] Confirm MVP scope, demo behavior, input mapping, reference profile, and
      budgets
- [x] Convert the repository to a Cargo workspace with the planned crate
      boundaries
- [x] Create `sleek-core`, `sleek-widgets`, `sleek-sim`, `sleek-demo`, and the
      `sleek-menu-demo` placeholder runner
- [x] Record the contract in `docs/mvp.md` and update the README roadmap
- [x] Apply shared workspace lints and release size profile

**Exit gate:** workspace builds; formatting, linting, and tests pass; core crates
compile as `no_std`; no MVP scope questions remain open.

### M1 — RGB565 band renderer and simulator

**Build**

- Integer geometry, RGB565 color, clipping, and filled rectangles
- Band renderer using a caller-provided 16-line buffer
- Display trait that flushes an arbitrary rectangular region with source stride
- Simulator backend with a full virtual RGB565 GRAM, window presentation, and
  headless snapshot output
- A deterministic test-pattern example

**Exit gate**

- The 240×240 test pattern appears in the simulator window
- Headless output matches expected pixel data
- Tests cover clipping, band boundaries, and flush rectangles
- UI code only ever receives the 16-line buffer; only the simulator holds the
  full panel

### M2 — Text, theme, and layout foundations

**Build**

- One bundled ASCII bitmap font with a recorded, compatible license
- Text measurement and drawing with clipping and left/center alignment
- Plain `Copy` theme/style data for colors, padding, borders, and typography
- Row/column layout helpers with padding, gap, fixed size, and fill behavior
- No wrapping, rich text, or general constraint solver

**Exit gate**

- A static screen shows a title, labels, and aligned values
- Snapshot tests cover text clipping and edge positions
- Unit tests cover layout helpers
- Rendering and layout contain no heap allocation or floating point

### M3 — Input, focus, and Button

**Build**

- Normalized events from the contract above
- Deterministic focus helper with clamping navigation
- Button widget with normal, focused, pressed, and disabled visuals
- Activation once on release while still focused
- Simulator key mapping and input event bridge
- Full-screen redraw on input events; no dirty tracking yet

**Exit gate**

- Keyboard input moves focus between buttons and activates one
- Focus boundary tests pass
- Snapshot tests cover button states and focus movement
- Screen updates are deterministic and testable without a window

### M4 — List, Slider, and complete demo

**Build**

- Menu/List navigation, row geometry, scrolling, and focus visibility
- Slider widget with range, step, clamped value, focused visual, and edit mode
- `sleek-demo` implementing the Display settings screen from section 3
- `sleek-menu-demo` host runner executing the demo in the simulator

**Exit gate**

- The complete demo is operable with simulator keys
- Focus scrolls the list; editing a slider is distinct from moving focus
- Reset restores all defaults
- Snapshot tests cover initial, scrolled, slider-editing, and reset states
- Demo logic builds without an allocator

### M5 — Partial redraw, target build, and release gate

**Build**

- Fixed-capacity damage tracking with full-screen fallback
- Band rendering and display flushing restricted to dirty regions
- Demo returns appropriate dirty rectangles for each event
- Minimal bare-metal `size-probe` binary:
  - no allocator
  - panic handler
  - fake display backend consuming pixels
  - reuses `sleek-demo`
- Recorded flash and static-RAM report
- Final README with actual build/test commands, architecture, and limitations

**Exit gate**

- Recording backend confirms partial flushes for focus changes and slider edits
- `sleek-core` and `sleek-widgets` compile for `thumbv6m-none-eabi` (and
  `sleek-demo` where applicable)
- The linked probe builds in release mode with no allocator
- Flash/static-RAM budgets are met or explicitly revised with recorded numbers
- Formatting, linting, and all tests pass
- MVP candidate is runnable and documented

## 6. Out of scope for MVP

- `.ui`/CSS-like markup compiler, procedural macros, hot reload
- Figma importer or design-token sync
- Hardware drivers, board support, DMA, timing, power, and stack validation
- Progress bar, toggle, checkboxes, images, icons, or extra widgets
- Second screens, navigation stacks, modals, or menus with submenus
- Touch, gestures, multi-touch, or pointer input
- Animations, transitions, tick-driven repaint, or kinetic scrolling
- Text wrapping, Unicode shaping, multiple fonts, or font rasterization at runtime
- Rounded primitives, anti-aliasing, alpha blending, shadows, gradients, vectors
- Async executors, RTOS integration, or threading
- Retained widget trees, reactive data binding, plugins, or accessibility

## 7. Post-MVP authoring path

Markup and Figma support are deliberately deferred until the runtime is proven.
The MVP keeps them feasible through these guardrails:

- The view is a pure function of application state, suitable for later generated
  view code.
- Visual choices are data in theme/style structs, not hardcoded inside widget
  logic.
- Application actions stay in application code; there is no hidden global state.
- Core crates have no allocator or OS assumptions that generated code would have
  to work around.
- Widgets can accept stable IDs later without changing the rendering model.

Planned order after MVP, subject to hardware availability:

1. **`.ui` + `.css` compiler:** host-side, producing Rust; static screens, styles,
   IDs, and generated actions; no parser on the MCU.
2. **Figma importer:** one-way export to `.ui` drafts and theme tokens, limited
   to a constrained auto-layout design kit.
3. **Hardware backend:** a reference MCU, display driver, encoder/button driver,
   DMA, timing, and stack measurements.

## 8. Known limitations of the MVP gate

- Passing MVP does not prove real display throughput, SPI bandwidth, DMA
  correctness, cache behavior, interrupt latency, or power use.
- Host snapshots verify deterministic pixels, not panel electrical behavior.
- The font is limited to ASCII; labels outside the chosen font must not be used.
- The reference target is a baseline compile/link profile, not a selected board.
