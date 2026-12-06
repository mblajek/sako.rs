# Playground SAKO (WebAssembly)

Interpreter SAKO w przeglądarce: czysty HTML/CSS/JS, bez frameworków i CDN. Rdzeń `sako` jest kompilowany do WASM przez crate `crates/sako-wasm` (interfejs `extern "C"`, bez `wasm-bindgen`). Program działa w Web Workerze, więc długie obliczenie nie blokuje strony; przycisk „Przerwij" kończy workera.

## Budowanie i uruchomienie

Z katalogu głównego repozytorium (obraz z `Dockerfile`; lokalny Rust z celem `wasm32-unknown-unknown` też wystarczy: `sh web/build.sh`):

    docker compose run --rm dev sh web/build.sh   # buduje i kopiuje web/sako.wasm (nie trafia do gita)
    python3 -m http.server -d web 8080            # podgląd: http://localhost:8080 (dowolny serwer plików statycznych)

Strona wymaga serwera HTTP (`fetch` modułu WASM i Web Worker nie działają z `file://`). Przykłady (`examples.js`) generuje `node web/make-examples.mjs` z `tests/from-books/programy/`.

## Test w przeglądarce

    node web/test/playground.mjs

Wymaga Playwrighta z Chromium (`npm i playwright`, `npx playwright install chromium`) i działającego podglądu. Zmienne: `URL` (domyślnie `http://localhost:8080/`), `PLAYWRIGHT` (ścieżka modułu, jeśli nie jest zainstalowany w zwykłym miejscu).

Wybiera przykład JL-106, uruchamia i porównuje wydruk znak w znak z wynikiem CLI (`web/test/jl106.expected`, wygenerowany: `sako -d jl106.dane jl106.sako`). Sprawdza też komunikat błędu translacji z numerem wiersza i przerwanie pętli nieskończonej. `web/test/shots.mjs` robi zrzuty w motywie jasnym i ciemnym.

## Interfejs WASM

Eksporty: `memory`, `sako_alloc(len) -> ptr`, `sako_free(ptr, len)`, `sako_result_len() -> usize`, `sako_version() -> ptr`,
`sako_run(src, src_len, data, data_len, keys, keys_len, max_steps: u32, drum_words: u32, flags: u32) -> ptr`.
Teksty to UTF-8 w pamięci modułu. `max_steps` 0 = domyślny limit, `drum_words` 0 = domyślny bęben, flaga 1 = POST MORTEM, `keys` to lista np. `1,5`. Dane po `DANE` w programie mają pierwszeństwo przed polem danych (jak w CLI). Wynik to JSON (długość z `sako_result_len`, zwolnić `sako_free`):

    {"ok":bool,"termination":"STOP 1"|"KONIEC"|…|null,
     "error":null|{"phase":"translacja|wykonanie|wywolanie","kind":"program|limit-krokow|nieobslugiwane","code":"BK"|null,"line":N,"message":"…"},
     "output":"…","soft":[{"code":"…","line":N}],"version":"…"}

`sako.js` opakowuje to w `Sako.load(url).run(source, {data, keys, maxSteps, drumWords, postmortem})`.
