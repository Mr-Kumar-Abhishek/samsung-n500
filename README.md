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

## Web, Legacy Protocols & Text-Browser Testing

The `site` web artifacts support modern responsive browsers (`128×160` through `1920×1080`) with strict `Content-Security-Policy` & `Referrer-Policy` headers, as well as legacy standards:

- **HTML5**: `site/index.html` (responsive CSS + WAP 2.0 `HandheldFriendly` / `MobileOptimized` meta tags)
- **HTML 4.01 Transitional**: `site/html4.html` (zero JavaScript, strict CSP)
- **HTML 3.2 Final**: `site/html3.html` (zero CSS, zero JavaScript, classic table layout)
- **WAP 1.1 (WML)**: `site/index.wml`

### Update Package Manager & Install Text Browsers

- **Debian / Ubuntu** (also used in GitHub Actions CI):
  ```bash
  sudo apt-get update && sudo apt-get upgrade -y && sudo apt-get install -y lynx links elinks w3m w3m-img
  ```
- **Alpine Linux**:
  ```bash
  sudo apk update && sudo apk upgrade && sudo apk add --no-cache lynx links elinks w3m w3m-image
  ```

### Timed Verification

```bash
START_TS=$(date +%s)
test -x /usr/lib/w3m/w3mimgdisplay || find /usr/lib -name w3mimgdisplay | grep -q w3mimgdisplay
for f in site/index.html site/html4.html site/html3.html; do
  T0=$(date +%s%3N)
  lynx -dump -nolist -width=80 "$f" | head -n 5
  links -dump -width 80 "$f" | head -n 5
  elinks -dump -dump-width 80 -no-references "$f" | head -n 5
  w3m -dump -cols 80 "$f" | head -n 5
  T1=$(date +%s%3N)
  echo "Verified $f in $((T1 - T0)) ms"
done
python3 -c "import xml.etree.ElementTree as ET; ET.parse('site/index.wml')"
echo "Total elapsed: $(($(date +%s) - START_TS))s"
```
