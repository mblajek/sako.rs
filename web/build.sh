#!/bin/sh
# Buduje moduł WASM i kopiuje go do web/.
# Uruchomienie z katalogu głównego repo: docker compose run --rm dev sh web/build.sh
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p sako-wasm
cp target/wasm32-unknown-unknown/release/sako_wasm.wasm web/sako.wasm
ls -l web/sako.wasm
