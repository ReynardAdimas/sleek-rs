# Size-probe report

## Environment

- Rust: `rustc 1.100.1 (20ddd0171 2026-11-25)`
- Target: `thumbv6m-none-eabi` (Cortex-M0+ baseline)
- Binutils: GNU `size` / `nm` 2.42
- Build: `cargo build --release` from `firmware/size-probe`
- Release profile: `opt-level = "s"`, LTO, one codegen unit, aborting panics

The binary links the complete Display settings app, RGB565 band renderer, dirty
render path, widgets, and the bundled font. The null display backend consumes
pixels with `black_box` so rendering is not removed by LTO.

## Result

```text
   text	   data	    bss	    dec	    hex	filename
   9172	      0	      0	   9172	   23d4	target/thumbv6m-none-eabi/release/sleek-size-probe
```

Section breakdown:

```text
.vector_table      192
.text             7388
.rodata           1592
.data                0
.bss                 0
```

## Budget check

| Metric | Measured | Budget | Result |
|---|---:|---:|---|
| Flash (`text + data`) | 9,172 bytes | 131,072 bytes | Pass |
| Static RAM (`data + bss`) | 0 bytes | 4,096 bytes | Pass |
| Heap allocation symbols | None | None | Pass |
| Band buffer | 7,680 bytes | 7,680 bytes | Pass |

The 7,680-byte band buffer is caller-owned stack storage in the probe and is not
part of static `.data + .bss`. Static RAM excludes stack usage, as defined in the
project memory contract.

No allocator is linked. The allocation-symbol check is documented in
[README.md](README.md).

## Limitations

- `memory.x` uses generic 128 KiB flash / 20 KiB RAM addresses for linking; it is
  not a selected board's memory map.
- This is a compile/link/size check, not execution on hardware.
- Stack high-water marks, SPI throughput, DMA behavior, cache behavior, interrupt
  latency, power consumption, and panel quirks remain hardware validation tasks.
