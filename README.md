# Samsung N500 Bare-Metal & WASM Rust OS (`samsung-n500`)

**Live Web Emulator:** [https://mr-kumar-abhishek.github.io/samsung-n500/](https://mr-kumar-abhishek.github.io/samsung-n500/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Interactive Dashboard](https://mr-kumar-abhishek.github.io/samsung-n500/cocomo.html)

A freestanding `#![no_std]` `#![no_main]` operating system kernel, bare-metal firmware image, interactive terminal simulator, and WebAssembly browser emulator written in Rust (zero external crates) modeled strictly on the **2002 Samsung N500** specifications from [`https://m.gsmarena.com/samsung_n500-328.php`](https://m.gsmarena.com/samsung_n500-328.php).

## Target Specifications

| Subsystem | Samsung N500 Specification | Rust OS Implementation |
|---|---|---|
| **Display** | **128 × 64** monochrome graphic LCD, blue backlight, **5-color LED**, **analog & digital clock**, **dynamic font size** | `MonoFramebuffer` (`1024 B`), `FontScale::{Normal, Large}`, `LedColor`, Bresenham/circle analog clock |
| **Memory & Quotas** | **1 MB** NOR flash, **128 KB** SRAM, no card slot; **100** phonebook + **speed dial**; **10/10/10** call logs; **30** SMS + templates | Static `MemoryBudget` + `N500Fs` CRC32 flash store |
| **Network & SIM** | Dual-band **GSM 900 / 1800**, Mini-SIM, CSD WAP (no GPRS, no EDGE) | Dual-band `GsmModem` + CSD state + Mini-SIM |
| **Sound** | Monophonic ringtones + vibration (no loudspeaker, no 3.5 mm jack) | `MonoAudio` (6 ringtones + vibra motor) |
| **Apps & Games** | **T9** predictive text, **Picture Messaging**, **WAP 1.1**, **Organizer & Alarm**, **Menu shortcuts** (`1..=7`), **Games** | Complete built-in `#![no_std]` suite (**Space Dodger**, **Mole Whack**) |
| **Battery & Colors** | Removable Li-Ion (**120 h** standby / **3 h 30 min** talk); **Silver, Black, Dark Gray, Sky Blue** | `PmuDriver` discharge model + 4 casing themes |

## Build & Verify

```bash
make test
make demo
make size
readelf -h -l -S target/release/n500-os
```

## License

Licensed under **GNU General Public License v2.0** (`GPL-2.0-only`). See [LICENSE](LICENSE).
