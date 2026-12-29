# COCOMO II.2000 Estimation Report — `samsung-n500`

- **Repository:** `Mr-Kumar-Abhishek/samsung-n500`
- **Model:** COCOMO II.2000 Post-Architecture (Embedded / `#![no_std]` Firmware + WASM Emulator)
- **Measured Non-Blank SLOC:** `3,492` (`3.4920 KSLOC`)

## Measured Module Breakdown

| Component | Non-Blank SLOC | KSLOC |
|---|---:|---:|
| `crates/n500-arch` | 341 | 0.3410 |
| `crates/n500-drivers` | 833 | 0.8330 |
| `crates/n500-kernel` | 582 | 0.5820 |
| `crates/n500-os` | 1,254 | 1.2540 |
| `crates/n500-sim` | 125 | 0.1250 |
| `crates/n500-wasm` | 78 | 0.0780 |
| `web/` (`index.html`, `style.css`, `app.js`) | 279 | 0.2790 |
| **Total** | **3,492** | **3.4920** |

## COCOMO II.2000 Parameters & Output

- **Scale Exponent ($E$):** $B + 0.01 \sum SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$
- **Effort Multiplier ($\prod EM_i$):** `1.00` (nominal baseline)
- **Nominal Effort ($PM$):** $2.94 \times (3.4920)^{1.0997} \times 1.00 \approx 11.63\text{ Person-Months}$
- **Nominal Schedule ($TDEV$):** $3.67 \times (11.63)^{0.28 + 0.2 \times (1.0997 - 0.91)} \approx 8.01\text{ Months}$
- **Firmware Footprint:** `30,928 / 1,048,576` bytes (`2.95%` of 1 MB Samsung N500 internal flash)
