#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "$0")"
export CARGO_TARGET_DIR="$PWD/target"
cargo build --locked --release --target wasm32-unknown-unknown -p omarchy-themes
cargo run --locked --quiet -p pack
cargo build --locked --release -p sunbird-omarchy-sync
