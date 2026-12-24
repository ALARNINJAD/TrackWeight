#!/bin/sh
set -eu
cargo test -p trackweight-core
cargo check -p trackweight-sensor --bins
cargo check -p trackweight
