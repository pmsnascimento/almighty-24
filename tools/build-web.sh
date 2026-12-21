#!/bin/sh
# Builds the browser version into web/dist (the files to publish). Needs the wasm32 target and wasm-bindgen-cli.
set -e
cd "$(dirname "$0")/../web"
cargo build --release --target wasm32-unknown-unknown
rm -rf dist && mkdir -p dist
cp -r site/* dist/
wasm-bindgen --target web --no-typescript --out-dir dist/pkg target/wasm32-unknown-unknown/release/almighty24_web.wasm
cp ../LICENSE dist/LICENSE
cp fonts/LICENSE-DejaVu.txt dist/LICENSE-DejaVu.txt
ls -l dist dist/pkg
