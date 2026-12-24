#!/bin/sh
set -eu
mkdir -p target/screenshots
cargo run -p trackweight -- --scene default --snap target/screenshots/scale-idle.png
cargo run -p trackweight -- --scene demo-dark --snap target/screenshots/scale-dark.png --at 2.5
cargo run -p trackweight -- --scene demo-light --snap target/screenshots/scale-light.png --at 2.5
cargo run -p trackweight -- --scene debug --snap target/screenshots/debug.png
cargo run -p trackweight -- --scene about --snap target/screenshots/about.png
