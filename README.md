<div align="center">

<img src="assets/AppIcon-1024.png" alt="TrackWeight icon" width="160">

# TrackWeight

**Turn your MacBook's Force Touch trackpad into a live streaming scale.**

A native macOS app written in Rust with [Rune](https://github.com/anomalyco/rune).<br>
Place an item on the trackpad and watch its weight stream in grams in real time.

[![Platform: macOS](https://img.shields.io/badge/platform-macOS-black.svg)](#requirements)
[![Language: Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)

</div>

<p align="center">
  <img src="assets/screenshots/scale-dark.png" alt="TrackWeight streaming weight (dark)" width="45%">
  <img src="assets/screenshots/scale-light.png" alt="TrackWeight streaming weight (light)" width="45%">
</p>

## Features

- **Live weight streaming** — continuously smooths Force Touch pressure into a live weight reading in grams. No start button, no calibration wizard, no result lock.
- **Live trace** — a five-second strip under the readout shows how the weight has moved over time.
- **Speed-aware motion** — a quick increase of 1 kg or more rattles the instrument plate like a tremor, growing stronger the heavier the load above 1 kg; a quick lift lets it dip and settle; and the readout leans in proportion to how fast the weight is changing. Strikes and drops send a shockwave dome out from the trace head, the peak caption glows when it climbs, and the status light breathes while capturing. Respects Reduce Motion.
- **Automatic zeroing** — tracks the idle baseline so an empty trackpad reads `0.0 g`, and returns to zero immediately when the item is lifted.
- **No finger required** — place an object on the trackpad and the streamed weight follows it directly.
- **Native desktop UI** — GPU-rendered with [Rune](https://github.com/anomalyco/rune): responsive layout, smooth number updates, no web view.
- **Light and dark appearance** — follows the macOS appearance automatically.
- **Debug tab** — inspect the detected trackpad device and raw touch diagnostics (pressure, position, axes, angle, density).
- **Fully Rust** — a small, testable streaming core plus an isolated FFI sensor adapter.

## Requirements

- macOS 13 or newer
- A MacBook with a Force Touch trackpad (Apple Silicon or Intel)
- To build from source: Rust 1.99.1 (`rustup` installs the pinned toolchain from `rust-toolchain.toml`)

## Build and run

```sh
git clone https://github.com/<your-name>/TrackWeight.git
cd TrackWeight
cargo run -p trackweight
```

The first build downloads dependencies and the pinned Rune revision and may take a few minutes.

### Build the `.app` bundle

```sh
./scripts/bundle-macos.sh
open dist/TrackWeight.app
```

This builds the release binary, generates `dist/TrackWeight.app` with `Info.plist` and the app icon, and ad-hoc signs it for local use. Gatekeeper will ask for confirmation the first time you open an unsigned/ad-hoc build downloaded from the internet.

### Hardware probe

To verify trackpad access and inspect raw frames:

```sh
cargo run -p trackweight-sensor --bin probe -- 5
```

Touch the trackpad while it runs to see raw `MtTouch` values.

### Headless screenshots

The app supports Rune's headless renderer for design iteration without a display:

```sh
./scripts/render-scenes.sh
```

Outputs PNGs into `target/screenshots/`.

## Usage

1. Open **TrackWeight**. The Scale tab starts streaming immediately.
2. Place an item gently on the Force Touch trackpad. The weight streams live in grams; move or lift the item and the value follows it.
3. If the reading is not zero with an empty trackpad, let it rest for a moment — the auto-zero baseline converges on the idle pressure.
4. Open **Debug** to see raw touch values and the auto-zero/history state, or **About** for limitations.

## How it works

```text
Force Touch trackpad
        │  MTTouch frames (MultitouchSupport.framework)
        ▼
trackweight-sensor   safe Rust adapter (dlopen/dlsym, callback queue)
        ▼  TouchSample
trackweight-core     rolling mean (10 samples) → auto-zero → smoothing
        ▼  streamed weight
apps/desktop         Rune UI application (Scale / Debug / About)
```

- **`crates/trackweight-core`** — deterministic, hardware-free streaming engine. Maintains a 10-sample rolling mean of the first touch's pressure, an automatic zero baseline, and low-pass display smoothing. Fully unit-tested.
- **`crates/trackweight-sensor`** — loads `MultitouchSupport.framework` at runtime, enumerates devices, registers a contact-frame callback, and converts raw `MTTouch` records into plain Rust `TouchSample` values. All `unsafe` FFI lives here.
- **`apps/desktop`** — Rune GPU-rendered application split into `app.rs` (state, sensor wiring, polling), `view.rs` (window layout and header), and `ui/` feature modules (`scale`, `debug`, `about`, `theme`, `widgets`).

### Project layout

```text
TrackWeight/
├── assets/                   icon + README screenshots
├── apps/
│   └── desktop/              Rune desktop application (`src/main.rs`, `app.rs`, `view.rs`, `ui/`)
├── crates/
│   ├── trackweight-core/     streaming measurement engine (no OS dependencies)
│   └── trackweight-sensor/   MultitouchSupport adapter + `probe` binary
├── scripts/                  bundle, test, render, icon scripts
├── Cargo.toml
├── rust-toolchain.toml
└── README.md
```

## Tests

```sh
cargo test -p trackweight-core
cargo check -p trackweight-sensor --bins
cargo build -p trackweight
```

## Versioning

TrackWeight follows [Semantic Versioning](https://semver.org/). The version is declared once under `[workspace.package]` in `Cargo.toml`; the About tab and the macOS bundle's `Info.plist` read it from there. Releases are tagged `vX.Y.Z`.

## Limitations

- TrackWeight uses Apple's private `MultitouchSupport.framework`. It is not available on the Mac App Store and may stop working after a macOS update.
- Requires physical contact for capacitive sensing; very light or non-conductive objects may not register.
- Readings are an uncalibrated pressure estimate and can drift. This is an educational and experimental tool, **not a certified weighing instrument**.
- Readings are not for safety-critical, medical, commercial, or trade use.
