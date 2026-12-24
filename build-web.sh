#!/bin/sh
# Builds the browser version into dist/web. Extra arguments go to cargo.
set -e
cd "$(dirname "$0")"
# Drawing and sound functions come from web/mq_js_bundle.js, so the linker must allow them to be missing.
RUSTFLAGS="-C link-arg=--allow-undefined" cargo build --release --target wasm32-unknown-unknown "$@"
mkdir -p dist/web
cp web/* dist/web/
cp "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/bet-the-base.wasm" dist/web/game.wasm
