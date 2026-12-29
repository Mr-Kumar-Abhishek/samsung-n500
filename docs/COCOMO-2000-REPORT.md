# COCOMO II.2000 & COCOMO 81 Engineering Report — `samsung-n500`

- **Repository:** `https://github.com/Mr-Kumar-Abhishek/samsung-n500`
- **Live Site:** `https://mr-kumar-abhishek.github.io/samsung-n500/`
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Cost Rate:** `$11,257.20 / PM` (`152 hrs / PM`, USD only)
- **Measured Non-Blank Rust SLOC:** `3,385` (`3.3850 KSLOC`)
- **Firmware Footprint:** `31,296 / 1,048,576` bytes (`2.98%`)

## COCOMO II.2000 & COCOMO 81 Estimates (USD)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 3.385 | 8.63 | 1,312.5 | 5.67 | 1.52 | **$97,203** |
| Basic COCOMO 81 — Semi-Detached | 3.385 | 11.76 | 1,786.8 | 5.92 | 1.98 | **$132,330** |
| COCOMO II.2000 — Nominal | 3.385 | 11.24 | 1,708.2 | 7.92 | 1.42 | **$126,512** |
| COCOMO II.2000 — Classical Calibrated | 3.385 | 4.77 | 724.3 | 5.89 | 0.81 | **$53,641** |
| COCOMO II.2000 — AI-Tools Calibrated | 3.385 | 1.95 | 296.9 | 4.46 | 0.44 | **$21,990** |

## Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
