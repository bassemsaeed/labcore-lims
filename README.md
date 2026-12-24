# LabCore — Egyptian Clinical Laboratory Management System (LIMS)

A modern, offline-first, white-label Clinical Laboratory Management System written in **Rust**, engineered for **Egyptian diagnostic medical labs** and compatible with **Windows 7 SP1 32-bit (`i686`)** as well as all modern Windows versions.

## Key Features
- **White-Label Lab Branding**: Customize Arabic/English Lab Name, Tagline, Logo, Director Signature/Stamp, Address, Phone/WhatsApp, and Brand Accent Color across the entire app and printed reports.
- **3-Tier Egyptian Test Ordering**: Order **12 ready-made Egyptian Checkup Packages**, **19 Clinical Profiles**, or **Standalone Single Tests** (e.g., Hemoglobin, Creatinine, ALT, TSH, Vitamin D alone) with automatic parameter deduplication, Contract/Syndicate discounts, Home Visit fees, and EGP billing.
- **Real-Time Auto-Calculated Dependent Results**: Automatically computes CBC indices (`MCV/MCH/MCHC`), 5 Absolute WBC counts, Indirect Bilirubin, Globulin, A/G Ratio, AST/ALT, bidirectional Urea ↔ BUN, CKD-EPI 2021 eGFR, Corrected Calcium, Friedewald LDL (with `TG ≥ 400` guard), VLDL, Non-HDL, HbA1c→eAG, HOMA-IR, Transferrin Sat %, UIBC, INR, and Urine ACR.
- **Bilingual Arabic RTL & English LTR UI + Reports**: Instant `العربية ↔ English` toggle powered by `cosmic-text` and bundled **IBM Plex Sans Arabic** fonts.
- **Customizable Modern PDF Reports & Live Preview**: Embedded pure-Rust **Typst** engine generating A4 Arabic RTL, English LTR, Bilingual, or Pre-Printed Letterhead reports (with visual normal-range bars, H/L/Critical badges, previous result trends, QR codes, and signature/stamp) + A5 / 80mm Thermal intake receipts.
- **Clinical Test Encyclopedia (دليل التحاليل)**: Searchable bilingual test guide with interactive Age/Sex Reference Range Simulator (Newborn → Infant → Child → Teenager → Adult M/F → Pregnant).
- **Multi-User Roles (RBAC)**: Receptionist, Lab Technician, and Admin/Lab Director sign-off with Argon2 password hashing, SQLite Online Backups, and Audit Logs.

## Default Demo Accounts
| Role | Username | Password |
|---|---|---|
| Admin / Lab Director | `admin` | `admin123` |
| Lab Technician | `tech` | `tech123` |
| Receptionist | `reception` | `recep123` |

## Building & Testing
```bash
# Run all unit & end-to-end tests
cargo test

# Build release binary (Linux / current host)
cargo build --release
```

### Building for Windows 7 32-bit (`i686`)
Use the included GitHub Actions workflow `.github/workflows/build-win7.yml` or run on Windows with Rust nightly + `rust-src`:
```powershell
cargo +nightly build --release --target i686-win7-windows-msvc -Z build-std=std,panic_abort
```
