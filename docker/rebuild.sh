#!/bin/sh
# Przebudowuje program `sako` i moduł WASM; serwer stron działa dalej.
# Użycie z hosta: docker compose exec sako przebuduj
cd /work || exit 1
ok=0
cargo build --release -p sako-cli || ok=1
if [ "$ok" = 0 ]; then
  ln -sf /work/target/release/sako /usr/local/bin/sako
fi
sh web/build.sh || ok=1
if [ "$ok" = 0 ]; then echo "przebudowa: OK"; else echo "przebudowa: BŁĄD (patrz wyżej)" >&2; fi
exit "$ok"
