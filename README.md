# sako.rs

Interpreter języka **SAKO** (System Automatycznego KOdowania) napisany w Rust. SAKO to polski język programowania wysokiego poziomu z lat 1959–1972, używany na maszynach XYZ, ZAM-2 i **ZAM-41**. Projekt odtwarza dialekt ZAM-41 tak wiernie, jak pozwalają zachowane podręczniki, łącznie z arytmetyką maszyny i formatem wydruków.

*An interpreter for SAKO, a Polish high-level programming language from 1959–1972 (XYZ, ZAM-2, ZAM-41 computers), written in Rust. Documentation is in Polish for now.*

## Stan

Działa interpreter wiersza poleceń `sako` dla dialektu ZAM-41 (kamienie M1–M4 z [projektu](docs/interpreter.md)):

- arytmetyka maszyny bit w bit: liczby całkowite 24-bitowe i ułamkowe 48-bitowe (mantysa 38 bitów), nadmiar i `NIWELUJ NADMIARY`, funkcje elementarne;
- wszystkie zdania sterujące (`GDY`, `POWTORZ`, `SKOCZ WEDLUG`, `GDY KLUCZ`, `GDY BYL NADMIAR` itd.), deklaracje, bloki, tablice, struktury, przypisanie wielokrotne;
- podprogramy, funkcje definiowane, formalne i `PODSTAW`, rozdziały (`IDZ DO ROZDZIALU`), bęben (`PISZ NA BEBEN`, `CZYTAJ Z BEBNA`), taśmy magnetyczne (`OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN`, `CHR`, `BTM`);
- wejście i wyjście: `DRUKUJ` (w tym `OKTALNIE` i `WIERSZ`), `CZYTAJ`, `TEKST`, `LINIA`, `SPACJA`, `STRONA`, formaty wydruku liczone dokładną arytmetyką dziesiętną;
- komunikaty błędów wykonania (kody z Dodatku H), przyczyna zakończenia programu, `POST MORTEM`, błędy translacji.

Czego jeszcze brak:

- wstawki SAS (`JEZYK SAS`) działają na emulowanym ZAM-41 w zakresie kodu własnego użytkownika; brak makrorozkazów i funkcji S, `SDY` oraz nazw formalnych podprogramu na liście (kod wyjścia 3 przy próbie użycia);
- tryb ZAM-2 (stały przecinek ze skalą, 18-bitowe całkowite);
- dwuprecyzja (`DOD…ABD`, `CZD`, `DRD`);
- zdania czołówki poza `PROBLEM`, `URUCHAMIANIE`, `KLUCZE`, `NIWELUJ NADMIARY` i `POST MORTEM` są rozpoznawane i pomijane; `OPISZ PROGRAM` nie wypisuje opisu.

**Testy z książek.** Programy z podręczników z oryginalnymi wydrukami (72 pliki, 152 przypadki w [tests/from-books/](tests/from-books/README.md)) dają dziś: **127 zgodnych**, 15 z różnicą w wydruku lub błędem wykonania i 10, których parser jeszcze nie przyjmuje. Brak przypadków nieobsługiwanych. Niezgodności są znane i wypisywane, bo część z nich to skany z niepewnym odczytem albo sporne reguły z [pytań otwartych](docs/sako/pytania-otwarte.md); test pilnuje, by lista się nie pogarszała.

## Budowanie

Całość działa w kontenerze jako usługa w tle (obraz `rust:trixie`, `Dockerfile`, `compose.yaml`):

```bash
cp .env.example .env                  # opcjonalnie: SAKO_PORT (domyślnie 8041)
docker compose up -d                  # buduje program i WASM, serwuje web/ na http://localhost:8041
docker compose logs -f                # postęp budowania i ewentualne błędy
docker compose exec sako cargo test   # testy
docker compose exec sako bash         # powłoka w kontenerze (katalog /work = repozytorium)
docker compose exec sako przebuduj    # po zmianie kodu: ponownie sako i WASM
docker compose down                   # zatrzymanie (wolumeny z cache zostają)
```

Program `sako` na dysk hosta (statyczny, musl, działa na każdym Linuksie x86_64; usługa nie musi działać):

```bash
./wyjmij ../sako                      # albo ./wyjmij (do ./sako), albo ./wyjmij ~/bin
```

Pierwszy start trwa kilka minut; błąd budowania trafia do logów, a kontener żyje dalej. Alternatywa bez usługi: `docker compose run --rm sako cargo test`.

## Użycie

Program `sako` jest w kontenerze na `PATH` (`docker compose exec sako sako [opcje] kod.sako`); ścieżki są względem repozytorium. Katalog `target/` leży na wolumenie Dockera, więc nie jest widoczny z hosta; pliki tymczasowe trzymaj gdzie indziej w repozytorium.

Jak pisać programy w SAKO: [docs/sako/00-przewodnik.md](docs/sako/00-przewodnik.md), gotowe przykłady w [examples/](examples/README.md).

```
sako [--interpretuj] [-z PLIK] [-d PLIK] [-m PLIK] [-b N[:PLIK]|R:M[:PLIK]] [-t S[:N]:PLIK[,…]]… [--limit S:N,K:N,C:N] [--konsola TRYB] [--rygor Z:KW6|Z:kw6] [--sprawdz] [--postmortem] [--do-sas PLIK] kod.sako
```

| Opcja | Znaczenie |
|---|---|
| `-d`, `--dane PLIK` | Dane dla `CZYTAJ`. Bez tej opcji dane idą ze standardowego wejścia. Jeśli program ma własne dane (po wierszu `DANE`), czyta tylko je. |
| `-b`, `--beben N` | Pojemność bębna w słowach (`40k` = 40·1024; domyślnie 40k). Bęben istnieje tylko w pamięci. |
| `-t`, `--tasma S[:N]:PLIK` | Stacja taśmowa S (`A`–`H` lub `0`–`7`) z kompletem szpul (opcję można powtarzać albo podać kilka taśm po przecinku: `-t A:p.tape,B:2:q.tape`; przecinek dzieli tylko przed nową stacją `S:` (`,B:`), poza tym należy do nazwy pliku). `N` (0–99) jak w `BLOK(N)`: szpule o numerach 0…N, więc `-t A:3:plik_a.xxx` to 4 szpule w `plik_a.0.xxx` … `plik_a.3.xxx` (numer przed ostatnim rozszerzeniem; bez rozszerzenia `plik.0`…). Na starcie wczytywane są istniejące pliki (brak = pusta szpula) i zakładana szpula 0. `ZMIEN` przełącza cyklicznie 0 → 1 → … → N → 0. `-t S:PLIK` bez liczby to jedna szpula w `PLIK` (bez numeru). Błędne `N` to błąd wywołania (kod 2). Blokady i zapis: akapit o współbieżności niżej. Format: docs/interpreter.md §4.5. |
| `-b`, `--beben N:PLIK` | Bęben trwały: na starcie wczytany z pliku, na końcu zapisany (słowa 24-bitowe po 3 bajty, big-endian). Brak pliku oznacza bęben pusty. Plik jest blokowany na czas działania. |
| `-b`, `--beben R:M[:PLIK]` | Bęben „rzeczywisty”: `M` to pojemność fizyczna bębnów (`R:64k`, `R:2x32k`, `R:3x64k` albo liczba słów). Obszar danych = `M` − system (23 152 słowa, JL: 65 536 − `BEB` 42 384) − program wynikowy na bębnie (obrazy kodu wszystkich rozdziałów i dane początkowe tablic). Program jest w tym celu kompilowany (bez wykonania, także z `--interpretuj`). Gdy danych nie zostaje albo plik jest większy od obszaru, błąd wywołania z bilansem: `bębny 3 × 64k = 196 608, system 23 152, kod 62 725, dane 110 731`. Zdanie czołówki `BEBEN : k` nie jest obsługiwane. |
| `--limit S:N,K:N,C:N` | Lista po przecinku (opcję można też powtarzać; każdy rodzaj najwyżej raz). `S:` limit czasu: liczba całkowita sekund (`S:2`) albo milisekund z przedrostkiem `m` (`S:500m`), ułamek (`S:0.5`) to błąd z podpowiedzią. `K:` limit kroków (`K:20k` = 20 000; przyrostki `k` = ×1000, `M` = ×1 000 000). `C:` najdłuższe czekanie na plik bębna lub szpuli zajęty przez inny proces (jak `S:`, np. `C:5`, `C:200m`; `C:0` = nie czekaj; domyślnie bez limitu); przekroczenie przy starcie: „plik zajęty: …”, kod 2, przy `ZMIEN` błąd wykonania (kod 1). Kończy ten limit z `S` i `K`, który padnie pierwszy. `0` = bez tego limitu; goła liczba (`--limit 5`) jest błędem. Czas pracy programu nie obejmuje oczekiwania na wejście ani na blokady plików. **Interakcja:** gdy standardowe wejście jest terminalem albo pojedynczy odczyt z niego czekał na dane co najmniej 200 ms (człowiek po drugiej stronie potoku, np. ssh, socat) (dane nie z `-d` ani z `DANE`), odczyt zeruje liczniki kroków i czasu, więc `S` i `K` dotyczą odcinka między odczytami; przy szybkim potoku lub przekierowaniu z pliku (np. CGI `./program < plik`) nie zeruje, limit chroni cały przebieg. Domyślnie `S:60`, bez limitu kroków. Po przekroczeniu błąd wykonania (kod 1; w POST MORTEM przyczyna 513). Także `limit=` w `sako.ini` (np. `limit = S:2,K:20k,C:5`); wbudowywane w plik `-z`. |
| `--klucze LISTA` | Klucze stolika operatora w stanie 1 dla `GDY KLUCZ`, numery 0-23 po przecinku (np. `--klucze 1,5,7`). To samo co `klucze=` w `sako.ini` (ta sama składnia, te same błędy, kod 2); ma pierwszeństwo przed plikiem, a zdanie `KLUCZE` w czołówce przed obiema. Wbudowywane w plik `-z`. |
| `--konsola TRYB` | Urządzenie programu: wyjście na stdout oraz dane ze stdin i z `-d`. Wartości `KW6`, `Kw6` (domyślna), `kW6`, `kw6`; pierwsza litera to wielkość liter na wyjściu, pisownia jednolita przyjmuje na wejściu tylko tę wielkość. Znak spoza KW6 na wejściu zatrzymuje program (kod 1). Także `konsola=` w `sako.ini`. Opis: docs/interpreter.md §4.5.1. |
| `--rygor Z:KW6\|Z:kw6` | Cały plik źródłowy musi być w KW6: litery tylko wielkie (domyślnie `Z:KW6`) albo tylko małe (`Z:kw6`), polskie litery jako `A◊`, bez tabulatorów. Naruszenie: kod 1. Także `rygor=` w `sako.ini`. Opis: docs/interpreter.md §4.5.2. |
| `--sprawdz` | Tylko kompiluje program (z rygorem) i kończy, bez wykonania i bez czytania danych. Kod 0 i pusty stdout, gdy poprawny. |
| `--postmortem` | Po zakończeniu wypisuje wartości zmiennych programu głównego (bloki do 15 elementów). |
| `-m`, `--maszyna PLIK` | Plik konfiguracji maszyny. Bez tej opcji używany jest `sako.ini` z bieżącego katalogu, jeśli istnieje. |
| *(domyślnie)* | **Kompilacja**: program jest tłumaczony na kod maszynowy ZAM-41 i wykonywany na emulatorze procesora. Obsługuje cały język (rozdziały, podprogramy, bęben, taśmy, `CZYTAJ`, zdania logiczne jako rozkazy, POST MORTEM, wielokrotne `PROGRAM`); obraz musi się zmieścić w pamięci adresowalnej 32768 słów, inaczej kompilator odmawia (błąd translacji 99 albo „nieobsługiwane przez kompilator (K5)”), a komunikat kończy się podpowiedzią o `--interpretuj` ([docs/kompilator.md](docs/kompilator.md) §12). Limit kroków (`--limit K:N`) liczy rozkazy emulatora. |
| `--interpretuj` | Eksperymentalne: wykonanie interpreterem zamiast kompilatora (bez limitu rozmiaru programu). Z `-z` buduje plik z tekstem programu (`SAKOEXE1`). |
| `-k`, `--kompiluj` | Przestarzałe, eksperymentalne: przyjmowane bez skutku (kompilacja jest domyślna); z `--interpretuj` to błąd wywołania. |
| `--do-sas PLIK` | Zapisuje listing SAS skompilowanego programu (wymusza kompilację; z `--interpretuj` błąd wywołania). |
| `-z`, `--zbuduj PLIK` | Zamiast uruchomić program, buduje samodzielny plik wykonywalny (niżej). Domyślnie program jest tłumaczony przy budowie i plik uruchamia obraz kodu ZAM-41 bez parsowania (`SAKOEXE2`); z `--interpretuj` plik niesie tekst programu (`SAKOEXE1`). Bęben, taśmy, klucze, limit i dane w obu wariantach jak niżej. |
| `--pomoc [TEMAT]` | Pomoc po polsku. Bez argumentu jeden ekran (ok. 25 wierszy: parametry pogrupowane, 1–2 wiersze na parametr). `TEMAT` to nazwa sekcji albo opcja, z myślnikami lub bez (`--pomoc beben`, `--pomoc --beben`, `-t`, `limit`, `ini`) i wypisuje opis jednego tematu; `--pomoc --` wypisuje pełną pomoc w sekcjach; nieznany temat wypisuje listę tematów (kod 2). Bez żadnych argumentów `sako` wypisuje trzy wiersze (`sako [...] program.sako`, `--help`, `--pomoc`) i kończy się kodem 2. |
| `--help [X]` | To samo po angielsku (krótka, `--help X`, `--help --`). Opcji `-h` nie ma. |
| `--wersja` | Wypisuje numer wersji (jeden wiersz, sama liczba). |

Wynik programu idzie na standardowe wyjście, komunikaty o błędach na standardowe wyjście błędów.

**Plik `sako.ini`** to proste wiersze `klucz = wartość`; komentarze od `;` lub `#` na początku wiersza albo po spacji (`out#1.bin` zostaje ścieżką), nieznany klucz daje ostrzeżenie na stderr, nagłówki `[sekcja]` są pomijane:

```ini
beben = 40k          ; jak -b (opcja wiersza poleceń ma pierwszeństwo)
tasma_a = 3:tasma.bin  ; jak -t A:3:tasma.bin, też samo PLIK (klucze tasma_a … tasma_h)
postmortem = tak     ; tak = jak --postmortem, nie = wyłączony; inna wartość to błąd
limit = S:2,K:20k,C:5  ; jak --limit (lista po przecinku; C: = czekanie na zajęte pliki)
klucze = 1,5,7       ; włączone klucze pulpitu (numery 0-23) dla GDY KLUCZ
```

Zdanie `KLUCZE` w czołówce programu ma pierwszeństwo przed `klucze=` z pliku.

**Samodzielny plik wykonywalny** (`-z`; kopia `sako` z dopisanym programem i ustawieniami; format w `docs/interpreter.md` §8.3):

```
sako -z prog -d dane.txt -b 40k -t A:1:tasma.bin --postmortem prog.sako
./prog < dane.txt
```

Do pliku trafiają: program, zawartość pliku `-d`, `klucze`, `postmortem`, `limit` (S, K, C), tryb konsoli oraz bęben i taśmy jako ustawienia domyślne (rozmiar bębna, ścieżki plików i liczba szpul kompletu, nie zawartość plików), z `sako.ini`/`-m` i z opcji. Uruchomiony plik ignoruje argumenty wiersza poleceń (działa jak `sako kod.sako` z wbudowaną konfiguracją).

Współbieżność (kilka procesów naraz, np. CGI, na tych samych plikach): dostęp do pliku bębna lub szpuli chroni wyłączna blokada na osobnym pliku `PLIK.lock` obok niego (tworzonym, jeśli go nie ma; zostaje po zakończeniu programu, można go zostawić). Blokada obejmuje cały dostęp do `PLIK`: wczytanie i zapis. Bęben jest blokowany przez cały czas działania. Z kompletu szpul blokowana jest tylko szpula założona na stacji: na starcie szpula 0 każdego kompletu, przy `ZMIEN` zdejmowana szpula jest zapisywana i zwalniana, a następna blokowana i wczytywana świeżo z dysku (inny proces mógł ją zmienić). Zapis jest atomowy (plik tymczasowy `PLIK.tmp`, `sync_all`, `rename` przy trzymanej blokadzie), więc przerwany proces nie zostawia uciętego pliku. Zapisywane są tylko pliki zmienione w trakcie działania (szpula tylko do odczytu może leżeć w katalogu bez prawa zapisu, jeśli program jej nie zmienia). Błąd zapisu jednego pliku nie przerywa zapisu pozostałych; wypisywane są wszystkie błędy, a kod wyjścia jest taki jak dla błędu programu, jeśli był, inaczej 2. Błąd wykonania nie wstrzymuje zapisu (stan z chwili błędu też trafia do plików). Kolejność zakładania blokad na starcie jest stała: bęben, potem stacje A–H, co wyklucza zakleszczenie przy starcie. Przy `ZMIEN` zakleszczenie dwóch programów jest możliwe (każdy trzyma szpulę, której chce drugi); chroni przed nim `--limit C:N`. Pliki bez `-b`/`-t` (pamięć) nie są blokowane.

**Kody wyjścia:**

| Kod | Znaczenie |
|---|---|
| 0 | program zakończony |
| 1 | błąd programu (błędy miękkie, np. `BC`, `XZ`, nie zmieniają kodu 0; są wypisywane na stderr po zakończeniu jako 64 gwiazdki, kod i wiersz): składnia, błąd translacji, błąd wykonania, przekroczony limit kroków lub czasu |
| 2 | błąd wywołania lub pliku (zła opcja, brak pliku, zły plik `sako.ini`, plik zajęty po upływie `C:`, błąd zapisu) |
| 3 | program używa czegoś, czego interpreter nie obsługuje (np. `SDY` we wstawce SAS) |

### Przykład

Plik `pierwiastki.sako`:

```
TRANSLACJA
CALKOWITE:K
TEKST
PIERWIASTKI
LINIA
*1)X=K
DRUKUJ(3):K
DRUKUJ(10,4):PWK(X)
LINIA
POWTORZ OD 1:K=1(1)5
STOP 1
KONIEC:0
```

Uruchomienie `sako pierwiastki.sako` wypisuje:

```
PIERWIASTKI
   1         +1.0000
   2         +1.4142
   3         +1.7321
   4         +2.0000
   5         +2.2361
```

## W przeglądarce

Katalog `web/` zawiera stronę z interpreterem skompilowanym do WebAssembly: edytor, dane dla `CZYTAJ`, klucze, POST MORTEM i przykłady z podręczników. Strona startuje razem z `docker compose up -d` (domyślnie <http://localhost:8041>). Opis:  [web/README.md](web/README.md).

## Podziękowania

Dla **[Acrimorisa](https://github.com/Acrimoris)** za zebranie i udostępnienie skanów dokumentacji SAKO, SAS i EOL (repozytoria `Everything_about_SAKO`, `Everything_about_SAS`, `Everything_about_EOL`), bez których ten projekt by nie powstał, oraz za kompilator [Simple_SAKO_Compiler](https://github.com/Acrimoris/Simple_SAKO_Compiler).

Dla autorów SAKO i podręczników z Zakładu Aparatów Matematycznych PAN i Instytutu Maszyn Matematycznych: L. Łukaszewicza, A. Mazurkiewicza, J. Szmeltera, K. Bałińskiej-Deloff, B. Jung, K. Lewandowskiego, J. Wierzbowskiego i innych.

## Licencja

Kod: [MIT](LICENSE).
