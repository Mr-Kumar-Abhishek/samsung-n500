# Samsung N500 Bare-Metal Capability Micro-Kernel OS (`samsung-n500`)

**Project Page:** [https://mr-kumar-abhishek.github.io/samsung-n500/](https://mr-kumar-abhishek.github.io/samsung-n500/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Web Report](https://mr-kumar-abhishek.github.io/samsung-n500/#cocomo)

A freestanding, zero-dependency `#![no_std]` `#![no_main]` capability micro-kernel operating system and bare-metal firmware image written in Rust, modeled strictly on the **2002 Samsung N500** specifications from [`https://m.gsmarena.com/samsung_n500-328.php`](https://m.gsmarena.com/samsung_n500-328.php).

## 4-Crate Capability Micro-Kernel Architecture

| Crate | Purpose |
|---|---|
| `n500-arch` | `_start` boot assembly, `VBAR_EL1` & ARMv4T vector tables, volatile MMIO wrappers, `-nostdlib` intrinsics |
| `n500-drivers` | `128×64` `MonoFramebuffer` + blue backlight + 5-color LED + dynamic fonts, 20-key keypad, 1 MB NOR flash, dual-band GSM 900/1800 + CSD, `MonoAudio` + vibration, Li-Ion PMU (`120h`/`3.5h`), service UART |
| `n500-kernel` | Least-privilege `CapSet`, bounded FIFO `IpcEndpoint<16>`, `IrqRing<16>`, `SramBudget` (128 KB), priority `Scheduler<8>`, RTC/Alarm `SysTimer` (Digital/Analog), `N500Fs` (`100` contacts + speed dial, `10/10/10` logs, `30` SMS + Picture Messaging) |
| `n500-os` | `#![no_std]` `#![no_main]` `kernel_main() -> !` firmware, 5 capability-isolated user-space servers (`N500System` with auto game pause/resume), T9, WAP 1.1, Organizer/Alarm, Space Dodger & Mole Whack, AT diagnostics |

## Build & Verify

```bash
make test
make size
readelf -h -l -S target/release/n500-os
```

## License

Licensed under **GNU General Public License v2.0** (`GPL-2.0-only`). See [LICENSE](LICENSE).
