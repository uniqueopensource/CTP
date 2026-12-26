#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --locked --release -p ctp-wasm --lib --target wasm32-unknown-unknown
mkdir -p dist/wasm
wasm-bindgen --out-dir dist/wasm --out-name ctp --target web target/wasm32-unknown-unknown/release/ctp_wasm.wasm
cargo build --locked --release -p ctp-wasm --bin ctp-wasm --target wasm32-wasip1
cp target/wasm32-wasip1/release/ctp-wasm.wasm dist/ctp-wasi.wasm
