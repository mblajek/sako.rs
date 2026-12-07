#!/bin/sh
# Buduje moduł WASM i kopiuje go do web/.
# Uruchomienie z katalogu głównego repo: docker compose exec sako sh web/build.sh
set -e
cd "$(dirname "$0")/.."
cargo build --profile wasm --target wasm32-unknown-unknown -p sako-wasm
cp target/wasm32-unknown-unknown/wasm/sako_wasm.wasm web/sako.wasm
ls -l web/sako.wasm
