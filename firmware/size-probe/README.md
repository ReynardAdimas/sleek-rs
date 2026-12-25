# sleek-size-probe

A standalone Cortex-M0+ link and size probe for `sleek-rs`. This is not
board-specific firmware: it uses a generic memory map and a null display backend
that consumes pixels through `core::hint::black_box` so rendering is retained by
LTO.

The crate is intentionally outside the host Cargo workspace so host builds and
tests do not try to compile Cortex-M assembly.

## Build

From the repository root:

```sh
rustup target add thumbv6m-none-eabi
cd firmware/size-probe
cargo build --release
```

The local `.cargo/config.toml` selects `thumbv6m-none-eabi` and passes `link.x`
to the linker. `memory.x` provides a generic 128 KiB flash / 20 KiB RAM layout,
not a particular MCU's memory map.

## Measure

```sh
size target/thumbv6m-none-eabi/release/sleek-size-probe
size -A -d target/thumbv6m-none-eabi/release/sleek-size-probe
```

Check for allocation symbols:

```sh
! nm -C target/thumbv6m-none-eabi/release/sleek-size-probe \
  | grep -E '__rust_(alloc|dealloc|realloc)|\bmalloc\b|\bfree\b'
```

The command succeeds when no allocation symbols are found.

See [REPORT.md](REPORT.md) for the current measurements and budget results.
