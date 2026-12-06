#!/bin/sh
# Wejście kontenera `sako`: buduje program i WASM, potem serwuje web/.
# Błąd budowania nie kończy kontenera: jest w logach, a serwer działa dalej.
cd /work || exit 1
PORT="${SAKO_INNER_PORT:-8041}"
echo "== sako: start, budowanie (przy pierwszym uruchomieniu kilka minut) =="
przebuduj || echo "== sako: budowanie nie powiodło się; wejdź (docker compose exec sako bash), popraw i uruchom: przebuduj ==" >&2
echo "== sako: serwuję web/ na porcie $PORT =="
exec python3 -m http.server --directory web --bind 0.0.0.0 "$PORT"
