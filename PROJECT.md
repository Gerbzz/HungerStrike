# HungerStrike — Project Architecture & Release Guide

**HungerStrike** (`Gerbzz/HungerStrike`, bundle `com.pwds.hungerstrike`) is an original, 100% Rust, offline-first kitchen inventory, receipt verification, meal planning, and grocery budget studio in the **PWDS Strike** desktop suite.

No account, cloud sync, telemetry, or paid OCR API is ever used. Receipt images and raw OCR text exist solely in memory during an active review session and are never persisted to disk or backups.

---

## 1. Workspace Architecture

HungerStrike is a two-crate Cargo workspace (`resolver = "2"`):

| Path | Crate | Responsibility |
| --- | --- | --- |
| `core/` | `hungerstrike-core` | Pure-Rust domain & SQLite engine (`rusqlite` bundled + backup API, `rust_decimal` exact arithmetic, `sha2` receipt source hashing). Owns receipt parsing, mandatory line-level reconciliation (`review`), inventory lots & zones (`fridge`, `freezer`, `pantry`), opt-in shelf-life estimation (`expiry`), recipe stock matching & combined shopping lists (`recipes`), weekly/monthly spending budgets (`budget`), portable JSON backup/preview/reconcile/replace with single-step undo (`backup`), safe legacy data migration (`migration`), and non-destructive corrupt-database recovery (`store`). |
| `desktop/` | `hungerstrike-rust-desktop` (`HungerStrike.exe` in portable releases) | Native desktop studio built on **Bevy 0.18** + **bevy_egui 0.39** (`egui 0.33`). Owns the procedural & glTF 3D virtual kitchen (`scene.rs`, `scene/food.rs`), in-process offline receipt OCR (`ocr.rs` via `ocrs` + `rten` with compiled-in detection/recognition models), plain-language reconciliation hints (`review_hints.rs`), OS font/data/portal integration (`platform.rs`), Win32 multi-size PE icon embedding (`build.rs`, `brand_icon.rs`), and the 5-tab Dark-Studio workspace (`theme.rs`, `ui.rs`, `ui/*`). |
| `assets/` | Runtime & build assets | `assets/recipes.json` (10 original bundled recipes), `assets/models/polyhaven/` (CC0 glTF 3D food proxies), `assets/ocr/` (CC-BY-SA-4.0 `ocrs` text detection & recognition `.rten` models compiled into the binary), and `assets/branding/` (original geometric pantry mark SVG/PNG/7-size ICO + PWDS marks). |
| `scripts/` | Build & branding verifiers | `verify_geometric_identity.py` (validates geometry-only master SVG, centered alpha PNG, 7-size `[16..256]` ICO, historical artwork SHA-256, and compiled Win32 PE icon resource tables) and `test_icon_resource_verifier.py` (negative-control unit tests). |

---

## 2. 2026 PWDS Strike Dark-Studio Modernization

HungerStrike defaults to the cohesive **PWDS Strike Dark-Studio** theme (`ui_theme: "pwds-dark-studio"`) while preserving 1-click **Light** (daylight) and **System** (OS-tracked, including Linux XDG portal watcher) modes persisted in local SQLite:

- **Studio Color Tokens (`desktop/src/theme.rs`):**
  - Canvas background `#111318`, studio rails `#181b22`, elevated cards `#1e222b`, interactive controls `#262b36`, recessed inputs `#0d0f14`, subtle borders `#2d3340` / `#222733`.
  - Primary **PWDS Strike Orange** `#f97316` (`#fb923c` bright accent, `#c2410c` active pill fill) with semantic emerald (`#34d399`), amber (`#fbbf24`), rose (`#f87171`), and sky (`#60a5fa`) status tokens.
  - Every foreground/surface, pill, badge, and CTA token pair in both Dark Studio and Light Studio is enforced by unit tests for **WCAG AA contrast (`>= 4.5:1` text, `>= 3.0:1` UI borders/indicators)**.
- **5-Workspace Studio Layout (`desktop/src/ui/`):**
  1. **Kitchen (`ui/kitchen.rs` & `scene.rs`):** Resizable left inventory rail (KPI summary cards, 2x2 storage zone selector, live stock search, soonest-expiry sorting, category audit) + interactive 3D Bevy viewport (pointer-drag orbit, scroll-wheel zoom, appliance door animation, 3D mesh raycast picking, responsive viewport HUD) + resizable right lot inspector & 3-day **Use first** priority queue.
  2. **Receipts (`ui/receipt.rs` & `ocr.rs`):** Offline PNG/JPEG OCR worker with cancellation & 60s timeout, **resizable side-by-side scanned receipt photo viewer** (`50%`–`250%` zoom + interactive Strike-orange OCR bounding-box overlays in transient RAM), per-line verification checkboxes, opt-in labelled expiry estimates, duplicate source detection, and live reconciliation progress inspector.
  3. **Meals (`ui/meals.rs`):** *Cook now*, *Use soon*, and *Plan next* recipe views with live ingredient search, stock-coverage progress bars, exact lot-consumption previews, multi-meal batch selection, and a persistent right-rail local shopping list.
  4. **Spending (`ui/spending.rs`):** 4-card KPI strip, proportional Food / Household / Tax cash-allocation bar, stock cost event ledger, and weekly/monthly budget gauges.
  5. **Data (`ui/data.rs`):** Segmented `Dark / Light / System` appearance switcher, local SQLite profile summary, portable JSON backup export / incoming preview / reconcile / replace with automatic restore-point undo, and immutable receipt & category audit trails.
- **Keyboard-First Navigation:** `1`–`5` switch workspaces, `A / F / Z / P` focus storage zones, `J / K` cycle visible stock lots, `R` resets 3D camera framing, arrow keys orbit/zoom, `T` toggles Dark/Light theme, `F1` / `?` opens the shortcuts modal, and `Esc` dismisses modals or clears selection.

---

## 3. Local Data Paths & Environment Overrides

| Platform | Default SQLite Location |
| --- | --- |
| Windows | `%LOCALAPPDATA%\HungerStrike\inventory.sqlite` |
| macOS | `~/Library/Application Support/HungerStrike/inventory.sqlite` |
| Linux | `$XDG_DATA_HOME/HungerStrike/inventory.sqlite` (`~/.local/share/HungerStrike/inventory.sqlite`) |

- `HUNGERSTRIKE_DATA_DIR`: Override the parent folder used for `HungerStrike/inventory.sqlite` (useful for isolated testing or portable profiles).
- `HUNGERSTRIKE_ASSETS_DIR`: Override runtime `assets/` discovery (by default resolved automatically from `./assets` adjacent to `HungerStrike.exe` or from the Cargo workspace root).

---

## 4. Local Development & Verification

### Prerequisites
- **Rust:** Stable toolchain via `rustup` (`x86_64-pc-windows-msvc` on Windows with Visual Studio C++ Build Tools & Windows 10/11 SDK `rc.exe`).
- **Python 3.10+:** Standard-library only (used by `scripts/verify_geometric_identity.py` and `scripts/test_icon_resource_verifier.py`).
- No external SQLite or Tesseract installation is required; both SQLite and `ocrs` + `.rten` OCR models are compiled directly into the binary.

### Build, Lint & Test Commands

```powershell
# Validate Cargo workspace manifests & formatting
cargo metadata --no-deps --format-version 1
cargo fmt --all --check

# Validate SVG/PNG/7-size ICO geometric branding & PE resource verifier tests
python scripts/verify_geometric_identity.py `
  --svg assets/branding/HungerStrike-geometric.svg `
  --png assets/branding/HungerStrike-geometric.png `
  --ico assets/branding/HungerStrike-geometric.ico `
  --original assets/branding/HungerStrike.png `
  --original-sha256 1652a8d642484ef78c6e4656c44d44ea132e595fcee3a3f92c1dd5b3d41d23c1
python scripts/test_icon_resource_verifier.py

# Lint, run all core + desktop tests, and build release binary (on unrestricted MSVC hosts / CI)
$env:STRIKE_REQUIRE_ICON = '1'
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p hungerstrike-rust-desktop
```

---

## 5. Windows Release Packaging & Launcher Metadata

- **Launcher Metadata (`strike-app.json`):** Declares canonical PWDS Strike Launcher fields (`id: "hungerstrike"`, `repo: "Gerbzz/HungerStrike"`, `lane: "bucket_b"`, `binary_name: "HungerStrike.exe"`, `portable_zip_pattern: "HungerStrike-windows-x64.zip"`, `appdata_dir: "%LOCALAPPDATA%\\HungerStrike"`, `ui_theme: "pwds-dark-studio"`).
- **Automated Windows Release (`.github/workflows/release-windows.yml`):**
  - Runs on `windows-latest` via `workflow_dispatch` and `v*` tags (`push.tags: ['v*']`).
  - Enforces geometric branding asset checks, `rustfmt`, `clippy -D warnings`, full workspace tests, and `STRIKE_REQUIRE_ICON=1` release compilation.
  - Verifies `HungerStrike.exe` x86_64 Windows GUI PE headers (`0x8664`, subsystem `2`) and all 7 embedded Win32 icon sizes (`16`–`256` px).
  - Stages `HungerStrike.exe`, runtime `assets/` (recipes, Poly Haven 3D models, branding, OCR notices/models, excluding repository gallery screenshots), `strike-app.json`, `PROJECT.md`, `README.md`, and `build-manifest.json` (with per-file and archive SHA-256 checksums, version, commit SHA, and binary metadata).
  - Packages POSIX-path `HungerStrike-windows-x64.zip` (plus `hungerstrike-<version>-windows-x64-portable.zip` and `SHA256SUMS.txt` for direct `PWDS-Strike-Launcher` discovery), uploads workflow artifacts, and publishes GitHub Releases automatically on `v*` tags.
