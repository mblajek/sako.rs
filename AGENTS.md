# AGENTS.md: przewodnik dla agentów (i ludzi)

`sako.rs` to interpreter języka **SAKO** (System Automatycznego KOdowania, Polska 1959–1972) w Rust, dialekt maszyny **ZAM-41**. Później może tu powstać kompilator SAKO→SAS→kod maszynowy i emulator ZAM-41. Specyfikacja języka została odtworzona ze skanów historycznych podręczników i leży w `docs/`.

## Zasady

1. **Specyfikacją jest `docs/sako/` i `docs/zam-41/`.** Kod ma się z nią zgadzać. Gdy zachowanie jest niepewne (`[wniosek]`, `[sprzeczność]`, pytanie w `docs/sako/pytania-otwarte.md`), robimy z niego **przełącznik polityki**, a nie ciche założenie. Opis przełączników: `docs/interpreter.md` §6.
2. **Współczesne implementacje nie są źródłem.** Kompilator Acrimorisa i interpreter z netlify nie definiują SAKO. Porównanie z nimi jest w `docs/implementacje.md`.
3. **Cytowanie.** `[G 61]` to źródło G, strona **PDF** 61 skanu. Identyfikatory źródeł są w `docs/sako/zrodla.md`. Każda reguła w dokumentacji ma odsyłacz i poziom pewności: `[pewne]`, `[jedno źródło]`, `[wniosek]` albo `[sprzeczność]`.
4. **Dialekty.** Główny jest ZAM-41 (źródła G, JL, SB, KO). ZAM-2/XYZ (W2, C1) to drugi tryb. Mińsk-22 pomijamy.
5. **Transkrypcji książek nie dodajemy do repozytorium** (prawa autorskie). Krótkie cytaty i fragmenty kodu są w porządku.
6. **Push (publikacja) tylko na wyraźną prośbę właściciela repozytorium.** Commity spójnych porcji pracy są w porządku, jeśli przechodzą fmt, clippy i testy.

## Budowanie i testy

```bash
docker compose up -d                          # usługa `sako` w tle: build + WASM + serwer web/ (port SAKO_PORT, domyślnie 8041)
docker compose logs -f                        # postęp budowania; błąd budowania nie zabija kontenera
docker compose exec sako cargo test           # dowolna komenda w działającym kontenerze
docker compose exec sako cargo clippy --all-targets
docker compose exec sako przebuduj            # po zmianie kodu: ponownie `sako` i web/sako.wasm
docker compose exec sako bash                 # powłoka; /work = repozytorium (bind mount), target na wolumenie
docker compose down                           # (bez -v, żeby zachować cache)
./wyjmij ../sako                              # statyczny `sako` (musl) z kontenera na dysk hosta
```

Alternatywa bez usługi: `docker compose run --rm sako cargo test`. `target/` jest na wolumenie, więc pliki tymczasowe z hosta trzymaj poza nim. Skrypty: `docker/start.sh`, `docker/rebuild.sh`.

Testy z książek leżą w `tests/from-books/` jako pliki `*.sako.md` (kod, dane, oczekiwany wydruk w jednym pliku; format w `tests/from-books/README.md`). Wydruki maszynowe z JL porównujemy po normalizacji spacji (`porównanie: spacje-luźne`), testy z G ściśle.

## Co czytać przy danym zadaniu

Rozmiary są przybliżone: tokeny ≈ znaki / 3. Cała dokumentacja to około 300 tys. tokenów, więc **nie wczytuj wszystkiego**. Wybierz pliki pod zadanie i czytaj je po nagłówkach (`grep -n '^#'`).

| Zadanie | Pliki |
|---|---|
| pisanie programów w SAKO | `docs/sako/00-przewodnik.md` (~5k), `examples/` |
| zrozumieć język na start | `docs/sako/01-przeglad.md` (~6k) |
| lekser | `02-leksyka-znaki-kody.md` (~12k), `11-gramatyka.md` §5 |
| parser | `11-gramatyka.md` (~16k), `04-wyrazenia.md` §2 i §9 (priorytety, minus jednoargumentowy) |
| arytmetyka Int24/Float48 | `03-liczby-i-arytmetyka.md` (~18k), `zam-41/architektura.md` (formaty słów) |
| wyrażenia i funkcje | `04-wyrazenia.md` (~24k) |
| sterowanie (`GDY`, `POWTORZ`…) | `05-zdania.md` (~26k) |
| deklaracje, bloki, pamięć | `06-deklaracje-i-pamiec.md` (~25k) |
| `DRUKUJ`, `CZYTAJ`, `TEKST`… | `07-wejscie-wyjscie.md` (~26k): algorytm formatowania i około 100 przypadków testowych |
| podprogramy i rozdziały | `08-podprogramy-i-rozdzialy.md` (~26k) |
| bęben i taśmy | `09-beben-tasmy.md` (~10k) |
| czołówka, kody błędów, POST MORTEM | `10-system-translator.md` (~18k) |
| tryb ZAM-2 | `12-dialekty.md` (~7k): tabela różnic i przełączniki |
| wstawki SAS | `13-wstawki-sas.md` (~14k) |
| emulator ZAM-41 | `docs/zam-41/architektura.md` (~9k), `docs/zam-41/rozkazy.md` (~13k) |
| projekt interpretera | `docs/interpreter.md` (~16k) |
| kompilator SAKO → ZAM-41 (M9) | `docs/kompilator.md` (~3k), `docs/interpreter.md` §3.7 |
| decyzje przy niepewnych regułach | `docs/sako/pytania-otwarte.md` (~8k) |
| historia, kontekst | `docs/sako/historia.md` (~8k) |
| porównanie z innymi implementacjami | `docs/implementacje.md` (~11k) |

## Układ repozytorium

```
crates/sako/          biblioteka: interpreter
crates/sako-cli/      program `sako` (wiersz poleceń)
docs/                 dokumentacja projektu (interpreter.md, implementacje.md)
docs/sako/            specyfikacja języka SAKO (po polsku)
docs/zam-41/          maszyna ZAM-41
docs/en/              (w przyszłości) tłumaczenie angielskie
examples/             przykładowe programy SAKO (`*.sako.md`, testowane)
tests/from-books/     programy z podręczników z oczekiwanymi wydrukami
```
