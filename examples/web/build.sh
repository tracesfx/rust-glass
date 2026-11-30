#!/bin/sh
# Builds the web example into examples/web/pkg. Needs the wasm32 target
# (`rustup target add wasm32-unknown-unknown`) and the wasm-bindgen CLI at
# the version in Cargo.lock (`cargo install wasm-bindgen-cli --version 0.2.130`).
# Serve examples/web over HTTP, for example with
# `python3 -m http.server -d examples/web`, and open it in a browser with
# WebGPU.
set -e
cd "$(dirname "$0")/../.."
cargo build --release --target wasm32-unknown-unknown -p web
wasm-bindgen --target web --no-typescript --out-dir examples/web/pkg \
    target/wasm32-unknown-unknown/release/web.wasm
# Check it without a browser window: see capture.js.
