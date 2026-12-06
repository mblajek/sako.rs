#!/bin/sh
# Buduje moduł WASM i kopiuje go do web/.
# Z hosta:  ~/projects/claude-sandbox/cbox rust sh web/build.sh   (z katalogu głównego repo)
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p sako-wasm
cp target/wasm32-unknown-unknown/release/sako_wasm.wasm web/sako.wasm
ls -l web/sako.wasm
