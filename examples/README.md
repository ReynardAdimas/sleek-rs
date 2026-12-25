# Examples

This directory contains runnable example packages for `sleek-rs`.

## `menu-demo`

The complete Display settings application. It demonstrates:

- RGB565 rendering through a 16-line band buffer
- Dirty-region rendering
- Encoder-style focus navigation
- Scrollable lists and stepped sliders
- Reset behavior
- Desktop-window and headless snapshot backends

### Run the interactive demo

From the repository root:

```sh
cargo run -p sleek-menu-demo
```

Controls:

- **Up / Left:** move focus up or decrease the edited value
- **Down / Right:** move focus down or increase the edited value
- **Enter / Space:** enter or leave slider edit mode, or activate Reset
- **Escape:** leave slider edit mode
- **Window close button:** exit

Use a larger window scale:

```sh
cargo run -p sleek-menu-demo -- --scale 4
```

### Generate a headless snapshot

```sh
cargo run -p sleek-menu-demo --no-default-features -- \
  --headless target/settings-demo.ppm
```

The example writes a 240×240 binary PPM image. The `--no-default-features` flag
disables desktop-window dependencies; `--headless` also works with default
features enabled.
