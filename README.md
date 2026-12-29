<p align="center">
  <a href="https://gerbzz.github.io/HungerStrike/"><strong>HungerStrike website</strong></a>
  &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/HungerStrike/releases/latest">Windows download</a>
  &nbsp; · &nbsp; <a href="https://gerbzz.github.io/HungerStrike/#ch-timeline">Gallery</a>
</p>

<p align="center">
  <img src="assets/branding/HungerStrike.png" alt="HungerStrike approved PWDS Strike v2 logo" width="144" height="144" />
</p>

<h1 align="center">HungerStrike</h1>

<p align="center">
  <strong>A free, local-first kitchen assistant in pure Rust: from the receipt to the fridge to dinner.</strong>
</p>

<p align="center">
  100% Rust &nbsp; · &nbsp; Windows x64 portable ZIP &nbsp; · &nbsp; Offline SQLite &amp; bundled OCR &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/HungerStrike/actions/workflows/release-windows.yml">Windows release CI</a> &nbsp; · &nbsp; <a href="https://github.com/Gerbzz/HungerStrike/actions/workflows/cross-platform.yml">Cross-platform CI</a>
</p>

<p align="center">
  <a href="https://gerbzz.github.io/HungerStrike/"><img src="docs/assets/hungerstrike-kitchen-dark.png" width="100%" alt="HungerStrike dark Kitchen view with 3D open refrigerator, selected bananas lot, expiry controls, and Use first queue using synthetic test data" /></a>
</p>
<p align="center"><sub>Windows 11 dark-theme capture of the 3D Kitchen workspace with labelled synthetic test data. <a href="docs/CAPTURE_2026-10-18_THEMES.md">Theme capture notes</a> · <a href="docs/CAPTURE_2026-10-21_GEOMETRIC.md">October 21 native Linux capture</a>.</sub></p>

## Three offline workflows

<p align="center">
  <img src="docs/assets/hungerstrike-overview.svg" alt="Scan receipt, Track pantry, and Cook & budget locally in HungerStrike." width="100%" />
</p>

HungerStrike scans grocery receipts on your own computer, requires line-by-line review before anything writes to inventory, tracks fridge, freezer, and pantry stock in a 3D kitchen, surfaces food that needs using first, matches bundled recipes against what you have, builds a local shopping list for missing ingredients, and tracks food spending and budgets in SQLite. No account, telemetry, cloud sync, or paid API is ever used.

## Quick start

1. Download **`HungerStrike-windows-x64.zip`** from the [latest Windows release](https://github.com/Gerbzz/HungerStrike/releases/latest) (verify with `Get-FileHash .\HungerStrike-windows-x64.zip -Algorithm SHA256` against `HungerStrike-windows-x64.zip.sha256` or `SHA256SUMS.txt`).
2. Extract the archive and run **`HungerStrike.exe`**. SQLite and the `ocrs` / `rten` OCR models are compiled directly into the executable, so no external runtime or Tesseract install is required.
3. Open **Receipts** (`2`) to import a PNG/JPEG receipt photo (max 8 MB / 40 MP) or paste receipt text. Check every line against the side-by-side preview until subtotal, tax, and total reconcile.
4. Explore **Kitchen** (`1`) to orbit the 3D fridge, freezer, and pantry (`A` / `F` / `Z` / `P`), set or estimate expiry dates, then switch to **Meals** (`3`) and **Spending** (`4`) to plan dinners and monitor weekly/monthly budgets.

> Receipt photos and raw OCR text live strictly in transient memory during active review and are never written to SQLite or JSON backups. Press <kbd>T</kbd> to toggle **Dark Studio** and **Light** themes, or <kbd>?</kbd> / <kbd>F1</kbd> for all keyboard shortcuts.

## Workspace gallery

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/hungerstrike-receipt-ocr.png"><img src="docs/assets/hungerstrike-receipt-ocr.png" width="100%" alt="HungerStrike dark Receipts workspace showing offline OCR draft lines, reconciliation checks, and mandatory verification boxes" /></a>
      <br/><strong>Offline receipt OCR &amp; per-line gate</strong><br/>
      Bundled <code>ocrs</code> reads receipt photos in-process. Verify every line's name, quantity, unit, category, price, and discount before saving. Duplicate receipts are detected automatically.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/hungerstrike-meals-planner.png"><img src="docs/assets/hungerstrike-meals-planner.png" width="100%" alt="HungerStrike Meals workspace showing Cook now, Use soon, and Plan next recipe matches with shopping list controls" /></a>
      <br/><strong>Meals from your kitchen</strong><br/>
      Ten original bundled recipes ranked across <em>Cook now</em>, <em>Use soon</em>, and <em>Plan next</em> with stock-coverage gauges, exact lot-consumption previews, and a persistent local shopping list.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/assets/hungerstrike-kitchen-light.png"><img src="docs/assets/hungerstrike-kitchen-light.png" width="100%" alt="HungerStrike daylight Light theme Kitchen workspace with 3D fridge and Use first priority list" /></a>
      <br/><strong>Dark Studio, Light &amp; System themes</strong><br/>
      Defaults to the PWDS Strike Dark-Studio palette with 1-click Light and OS-tracked System themes persisted in SQLite, unit-tested for WCAG AA contrast.
    </td>
    <td width="50%" valign="top">
      <a href="docs/assets/hungerstrike-recovery.png"><img src="docs/assets/hungerstrike-recovery.png" width="100%" alt="HungerStrike non-destructive SQLite recovery banner preserving an unreadable database file beside the 3D kitchen" /></a>
      <br/><strong>Durable SQLite &amp; JSON backups</strong><br/>
      Portable JSON backup, preview, reconcile, and replace with single-step undo, safe atomic legacy migration, and non-destructive corrupt-database recovery.
    </td>
  </tr>
</table>

### What works vs. planned

| Area | Status |
| --- | --- |
| **Receipts & offline OCR** | Implemented (`ocrs` + `rten` compiled in; side-by-side split photo viewer with zoom & bounding-box overlays; tested in CI on synthetic receipts only — real creased/faded thermal receipts still require line-by-line review) |
| **Expiry cues** | Implemented (receipts never invent silent dates; type package dates or opt into clearly labelled `(estimate)` shelf-life hints) |
| **3D Kitchen & inventory** | Implemented (Bevy 0.18 + Poly Haven CC0 food proxies; illustrative fridge/freezer/pantry — does not reconstruct a real kitchen from photos) |
| **Meals & shopping list** | Implemented (10 bundled starter recipes, stock-coverage ranking, lot-consumption preview, multi-meal missing-item shopping list) |
| **Spending & budgets** | Implemented (exact `rust_decimal` cash flow, food/household/tax allocation bar, refunds, weekly and monthly budget gauges) |
| **Data, themes & recovery** | Implemented (Dark Studio / Light / System themes, JSON backup preview/reconcile/replace with undo, safe SQLite migration and recovery) |
| **Platforms & packaging** | Windows x64 portable ZIP automated via [`.github/workflows/release-windows.yml`](.github/workflows/release-windows.yml) (optional Azure Artifact Signing when configured; no MSI installer yet). Linux (`x86_64`) and macOS (`arm64`) build/test in [`.github/workflows/cross-platform.yml`](.github/workflows/cross-platform.yml) (CI-verified, not hands-on tested). Camera capture, Android (stale [`android-preview`](https://github.com/Gerbzz/HungerStrike/tree/android-preview) branch), and iOS are not yet supported. |

## Development

<details>
<summary><strong>Workspace guide</strong> · Two Rust crates, 3D assets, bundled OCR &amp; local data paths</summary>

HungerStrike is a pure-Rust workspace (`resolver = "2"`). See [PROJECT.md](PROJECT.md) for the full architecture guide, [docs/launch.md](docs/launch.md) for launch notes, and [docs/workflow.md](docs/workflow.md) for the workflow walkthrough.

| Path | Package / Role | What it does |
| --- | --- | --- |
| [`core/`](core/) | `hungerstrike-core` | Pure-Rust domain & SQLite engine (`rusqlite` bundled + backup API, `rust_decimal` exact arithmetic, `sha2` receipt hashing): receipt parsing & mandatory line review, zone inventory, opt-in expiry estimates, recipe matching & shopping list, spending budgets, portable JSON backup/undo, safe atomic migration, and corrupt-DB recovery. |
| [`desktop/`](desktop/) | `hungerstrike-rust-desktop` (`HungerStrike.exe`) | Native desktop studio on Bevy 0.18 + `bevy_egui` 0.39 (`egui` 0.33): procedural & glTF 3D virtual kitchen, in-process offline `ocrs` OCR worker with 60s timeout/cancel, plain-language reconciliation hints, OS portal/font integration, Win32 7-size PE icon embedding, and the 5-tab workspace. |
| [`assets/`](assets/) | Runtime & build assets | `recipes.json` (10 original starter recipes), `models/polyhaven/` (CC0 glTF food proxies), `ocr/` (CC BY-SA 4.0 `text-detection.rten` & `text-recognition.rten`), and `branding/` (approved PWDS Strike v2 logo & geometric identity assets). |
| [`scripts/`](scripts/) | Verification tooling | `verify_geometric_identity.py` and `test_icon_resource_verifier.py` validate branding assets and compiled Win32 PE icon resource tables. |

**Local SQLite data paths** (override with `HUNGERSTRIKE_DATA_DIR`, or override runtime assets with `HUNGERSTRIKE_ASSETS_DIR`):
- **Windows:** `%LOCALAPPDATA%\HungerStrike\inventory.sqlite`
- **macOS:** `~/Library/Application Support/HungerStrike/inventory.sqlite`
- **Linux:** `$XDG_DATA_HOME/HungerStrike/inventory.sqlite` (`~/.local/share/HungerStrike/inventory.sqlite`)

</details>

<details>
<summary><strong>Build, test &amp; verify from source</strong></summary>

Prerequisites: stable Rust ([rustup](https://rustup.rs)), plus Visual Studio C++ Build Tools & Windows SDK on Windows, Xcode Command Line Tools on macOS, or `pkg-config libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev build-essential` (with XDG desktop portal or `zenity` at runtime) on Debian/Ubuntu Linux. SQLite and `ocrs` are compiled in.

```powershell
# Formatting, Clippy, tests, and Windows release build (with embedded 7-size PE icon)
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
$env:STRIKE_REQUIRE_ICON = '1'
cargo build --locked --release -p hungerstrike-rust-desktop

# Run release binary
# Windows: .\target\release\hungerstrike-rust-desktop.exe
# macOS / Linux: ./target/release/hungerstrike-rust-desktop
```

Isolated synthetic captures can be generated with `HUNGERSTRIKE_CAPTURE_DEMO` (`kitchen`, `selected`, `receipt`, `receipt-photo`, `plan-next`, `spending`, `about`, `launch`), `HUNGERSTRIKE_CAPTURE_PATH`, `HUNGERSTRIKE_CAPTURE_THEME`, `HUNGERSTRIKE_CAPTURE_EXIT=1`, and a throwaway `HUNGERSTRIKE_DATA_DIR`.

</details>

<details>
<summary><strong>Verification status &amp; historical captures</strong></summary>

See [verification.md](verification.md), [docs/CAPTURE_2026-10-21_GEOMETRIC.md](docs/CAPTURE_2026-10-21_GEOMETRIC.md), [docs/CAPTURE_2026-10-18_THEMES.md](docs/CAPTURE_2026-10-18_THEMES.md), and [docs/CAPTURE_2026-10-17.md](docs/CAPTURE_2026-10-17.md) for dated CI runs, capture hashes, and limits:

- **CI coverage:** Hosted Windows, Linux, and macOS workflows validate formatting, Clippy (`-D warnings`), workspace unit/integration tests (covering receipts, ledger, budgets, backups, recipes, database recovery, expiry estimates, bundled OCR on synthetic images, migration regressions, and app actions), and release packaging.
- **Migration safety:** Legacy SQLite migration uses SQLite's backup API and atomic no-clobber publication without deleting original files; unreadable, locked, or conflicting paths halt startup cleanly rather than opening an empty kitchen.
- **Known limits:** Automated CI captures and synthetic receipt tests do not replace hands-on click-through testing across diverse GPUs, DPI settings, screen readers, or real crumpled thermal receipts.

</details>

## Data, privacy &amp; credits

No account, telemetry, cloud sync, or runtime network call. Receipt photos and OCR text stay in memory until you confirm or discard; only reviewed fields and sanitized audit metadata are stored locally. All captures and fixtures in this repository use **synthetic test data** with invented prices.

- **Receipt OCR:** [ocrs](https://github.com/robertknight/ocrs) and [rten](https://github.com/robertknight/rten) by Robert Knight (MIT OR Apache-2.0).
- **OCR models:** Published `ocrs` text detection and recognition models (CC BY-SA 4.0), redistributed unmodified; sources and SHA-256 hashes in [assets/ocr/NOTICE.md](assets/ocr/NOTICE.md).
- **3D food models:** [Poly Haven](https://polyhaven.com) (CC0); see [assets/models/polyhaven/PROVENANCE.md](assets/models/polyhaven/PROVENANCE.md).
- **Frameworks &amp; storage:** Built with [Bevy](https://bevyengine.org), [egui](https://github.com/emilk/egui), and SQLite via `rusqlite`.
- **Branding:** HungerStrike's geometric pantry mark is original ([identity notes](assets/branding/GEOMETRIC-IDENTITY.md)); historical dormouse artwork and v2 icon provenance are preserved in [assets/branding/provenance.json](assets/branding/provenance.json). PWDS company marks appear only on the launch screen and in About.

No license has been chosen yet for HungerStrike's own source code. Bundled third-party files keep their own licenses as listed above.

Part of the PWDS Strike suite by [ProWebDevSolutions](https://prowebdevsolutions.com). See the other [Strike repositories](https://github.com/Gerbzz?tab=repositories&q=Strike).
