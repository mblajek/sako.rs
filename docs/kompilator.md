# Kompilator SAKO → ZAM-41: projekt (M9)

Stan: etap K1 zrobiony (szkielet, podzbiór języka, harness różnicowy; §8), K2–K5 w projekcie. Skróty linków jak w [interpreter.md](interpreter.md): `06`, `08`, `13`, `ARCH` = [zam-41/architektura.md](zam-41/architektura.md), `ROZK` = [zam-41/rozkazy.md](zam-41/rozkazy.md), `PO` = [pytania-otwarte](sako/pytania-otwarte.md).

## 1. Cel

`sako -k prog.sako` tłumaczy program SAKO na kod maszynowy ZAM-41 i wykonuje go na emulatorze procesora (`zam41/cpu.rs`). `--sas PLIK` zapisuje listing w języku SAS (do czytania i porównań). Później `-z` z `-k` zbuduje plik wykonywalny z emulatorem i obrazem pamięci (znacznik `SAKOEXE2`, §8.3 interpretera).

Interpreter zostaje **wzorcem**. Każdy program, który kompilator obsługuje, musi dać ten sam wydruk co interpreter. Różnica oznacza błąd kompilatora albo regułę, której interpreter nie modeluje jak maszyna. Ten drugi przypadek kończy się decyzją w PO i zmianą jednej ze stron.

## 2. Czego źródła nie mają, a co trzeba zastąpić

Kodu translatora SAKO ani biblioteki (SO-141, Część III „Biblioteka”) nie ma w korpusie. Znamy tylko:
- układ pamięci programu [06 §6.2; G 244–245; JL 32, 75];
- układ podprogramu i podstawianie argumentów [13 §5; G 354–356];
- rozkazy maszyny [ROZK];
- przyczyny zakończenia [ROZK §7.2].

Dlatego:

- **Arytmetyka, sterowanie, pamięć, podprogramy** są tłumaczone na prawdziwe rozkazy: `DOA`, `MNM`, `DOZ`, `SMA`, `SOB`, `SSL`/`WRO`, modyfikacja B i adresowanie pośrednie.
- **Usługi systemu wykonania** liczy gospodarz (Rust), a nie kod ZAM-41. Należą do nich `DRUKUJ` (formatowanie), `CZYTAJ`, `TEKST`, funkcje elementarne, konwersje dziesiętne, bęben, taśmy, `ZMIEN`, `POST MORTEM` i błędy wykonania. Wywołanie usługi wygląda jak wywołanie podprogramu bibliotecznego:

  ```
  SSL RT_n
  <słowa parametrów: adresy z bitami B/P>
  ```

  `RT_n` to słowo w obszarze biblioteki (w programie: „podprogramy dołączane na końcu rozdziału” [G 353]). Gospodarz przechwytuje LR = `RT_n`, czyta parametry spod ULR i wraca na pierwsze słowo za parametrami. Mechanizm jest ten sam co pułapki wstawek (`interp/sas.rs`) i makr (`interp/sas_macros.rs`). Usługi mogą później zostać zastąpione kodem SAS bez zmiany kodu wywołującego.

## 3. Układ pamięci

Jak w interpreterze (§3.7 [interpreter.md](interpreter.md)), bo to ta sama pamięć:

| Adresy | Zawartość |
|---|---|
| 0–855 | obszar SO: wektory 4/5, wejścia P06–P31, pułapki gospodarza; obszar biblioteki `RT_n` |
| od 856 | kod rozdziału: kolejne jednostki (program główny, podprogramy z ramkami [13 §5.1]), stałe, miejsca robocze |
| od góry pola w dół | zmienne proste, bloki, tablice (algorytm [06 §6.3]) |

Rozdział jest osobnym obrazem kodu ładowanym na to samo miejsce przy `IDZ DO ROZDZIALU` (regeneracja [G 215]). Pole bloków jest wspólne dla rozdziałów [G 216].

Zmienne proste mają w skompilowanym programie stałe adresy, więc wstawki SAS dostają je bez kopiowania. To ich naturalne środowisko [13 §1.4].

## 4. Tłumaczenie

- **Wyrażenia.** Na wejściu jest postać pośrednia interpretera (`interp/code.rs`, `Op`, RPN po stacji rozrządowej Dijkstry). Generator ma stos czasu kompilacji z operandami: stała, zmienna, wartość w AM, miejsce robocze. Kod powstaje dopiero przy działaniu. Całkowite są w A, ułamkowe w AM; pośrednie wyniki idą do miejsc roboczych jednostki.
- **Całkowite:**
  - `+`/`−`: `DOA`/`ODA`;
  - `×`: `MNM` (iloczyn 46-bitowy; wynik i nadmiar wg §6);
  - `/` i `MOD`: `DZD`;
  - nadmiar w rejestrze N, który jest wskaźnikiem SAKO (PO 10.6).
- **Ułamkowe:** `DOZ`/`ODZ`/`MNZ`/`DZZ`. To te same działania `Flt48`, więc wynik jest identyczny z interpreterem z konstrukcji. Konwersje całkowita ↔ ułamkowa: `NOR`/`WBM`/`OKZ` albo usługa gospodarza (do ustalenia testami).
- **Bloki:** indeks liczony do B, dostęp `UMA baza +`. Dla elementów ułamkowych `UAD baza +` z podwójnym B, bo maszyna ma podwójną modyfikację właśnie dla liczb dwusłowowych [ROZK §2]. `STRUKTURA`: wymiary w słowach pamięci.
- **Sterowanie:**
  - `SKOCZ DO`: `SKO`;
  - `GDY`: porównanie na `ODA`/`ODZ` i `SMA`/`SZA` albo `POB` (z regułami ±0);
  - `SKOCZ WEDLUG`: tablica skoków przez `SSE` albo modyfikację B;
  - `POWTORZ`: kod wg 05 §6, ze zmienną sterującą w pamięci.
- **Podprogramy:** ramka z G 354: `F'`, `SKO * + n`, po dwa słowa na parametr.
  - Wywołujący wpisuje argumenty do ramki i robi `SSL F'`; powrót to `WRO F'`.
  - Bloki przechodzą przez nazwę jako `SKO baza +`.
  - Wynik funkcji wraca w A albo A,M [G 356].
  - Funkcje formalne (`E'`, `E"`) dostają prawdziwe adresy, a nie zastępcze jak w interpreterze.
- **Wstawki SAS:** asembler wstawek (`sas/`) wkleja kod w miejscu zdania; nazwy z listy dostają prawdziwe adresy.

## 5. Testy

- **Różnicowe:** każdy program korpusu (`tests/from-books`), przykłady i programy z testów interpretera idą obiema drogami; wydruki muszą być równe. Miara postępu to liczba programów zgodnych / obsługiwanych / nieobsługiwanych przez kompilator.
- **Jednostkowe:** generator dla pojedynczych zdań (oczekiwany listing SAS dla prostych przypadków).

## 6. Decyzje do podjęcia przed implementacją

1. **Nadmiar całkowity (PO 1.2).** Interpreter zawija wynik dopełnieniowo do 24 bitów (`Wrap24`). Maszyna wg KO obcina moduł od strony najstarszych bitów i zostawia znak [ROZK §1.1, `DOA`]: 8 388 607 + 1 daje 0 (moduł 2^23 mod 2^23), a nie słowo `-0`/`-8 388 608` jak przy zawinięciu dopełnieniowym. PO 1.2 wskazywał KO jako źródło rozstrzygnięcia, więc decyzja powinna przejść na obcinanie modułu (nowy wariant polityki) [wniosek].
2. **Znak zera całkowitego.** Maszyna daje −0 wg reguł [ROZK §1.3]; interpreter normalizuje wyniki do +0. To wpływa najwyżej na wydruk `-0` i wymaga decyzji, jak `DRUKUJ` pokazuje −0 całkowite.
3. **Mnożenie całkowite:** który fragment iloczynu `MNM` jest wynikiem SAKO i kiedy jest nadmiar (naturalnie: M z modułem iloczynu mod 2^23, nadmiar gdy moduł A ≠ 0) [wniosek].

## 7. Etapy

| Etap | Zakres | Odbiór |
|---|---|---|
| K1 **[zrobiony, §8]** | szkielet: moduł `compile/`, generator do SAS-owej postaci symbolicznej, konsolidacja i obraz, usługi `RT_n`, `sako -k`, `--sas`; całkowite wyrażenia, przypisanie, `DRUKUJ` całkowite, `TEKST`, `LINIA`, `SPACJA`, `SKOCZ DO`, `GDY`, `STOP`, `KONIEC`; harness różnicowy | pierwsze programy korpusu zgodne |
| K2 | ułamkowe, konwersje, funkcje standardowe (usługi), `POWTORZ` z gwiazdkami, `GDY BYL NADMIAR`, `GDY KLUCZ` | większość programów bez bloków i podprogramów |
| K3 | bloki, `TABLICA`, `STRUKTURA`, `CZYTAJ`/`DRUKUJ` bloków, przypisanie wielokrotne | JL 2–8 |
| K4 | podprogramy, funkcje, funkcje formalne, `PODSTAW`, wstawki SAS bez kopiowania | JL 9–11, SB |
| K5 | rozdziały, bęben, taśmy, `CZYTAJ`, POST MORTEM, plik wykonywalny `-z -k` | cały korpus |

## 8. Stan K1

Kod: `crates/sako/src/compile/` (`mod.rs`, `asm.rs`, `gen.rs`, `rt.rs`), widok analizy interpretera `interp/k1.rs`. CLI: `sako -k prog.sako`, `sako --sas listing.sas prog.sako` (`--sas` włącza `-k`). Rdzeń: `compile::compile(&Program) -> Result<Image, RunError>`, `compile::run(&Image, input, out, &RunConfig) -> Result<Termination, RunError>`, `compile::run_machine` (zwraca też rejestry i pamięć do testów), `runner::run_program` z `RunSettings::compiled = true`, `runner::compile_source` (listing).

**Potok.** `compile` buduje `Interp::new(&program)`, więc błędy analizy statycznej (typy, etykiety, deklaracje) są te same co w interpreterze. Generator czyta z interpretera tylko przez `Interp::k1_view`: postać pośrednią wyrażeń (`Op` jako `K1Op`), sloty zmiennych, cele przypisań, etykiety i zakres programu głównego. Zdanie lub działanie spoza podzbioru to `ErrorKind::Unsupported` z tekstem „nieobsługiwane przez kompilator (K1): …”. Program z podprogramami, kilkoma rozdziałami, `PROBLEM` z wieloma wykonaniami albo `KONIEC : n` wskazującym inny rozdział też jest odrzucany.

**Postać symboliczna** (`asm.rs`): `Program` to ciąg pozycji `Item` (etykieta, znacznik wiersza źródła, rozkaz `ope adres [+] [*]`, słowo parametru z adresem, słowo danych). Adres to symbol z przesunięciem (`Operand`): etykieta, zmienna prosta, stała z puli, miejsce robocze, wejście usługi `RT_n`, adres bezwzględny. `Program::link` układa pamięć i podstawia adresy, `Program::listing` drukuje listing SAS.

**Układ pamięci obrazu:**

| Adresy | Zawartość |
|---|---|
| 0–855 | obszar SO jak w interpreterze (`init_so_area`), ale wektory 4 i 5 to `STO 504`/`STO 505` (K1 nie ma działań ułamkowych); wejścia usług w 96–111 |
| 856… | kod programu głównego, od pierwszego zdania; na końcu `RT_KONIEC` albo `RT_KONIEC_TEKSTU` |
| za kodem | pula stałych (bez powtórzeń), miejsca robocze (stos wartości pośrednich wyrażeń), zmienne proste (jedno słowo każda, kolejność slotów interpretera, stałe adresy) |
| dalej | pole bloków: w K1 puste. Układ bloków ma być jak w interpreterze (`shift` = 856 + kod + stałe + miejsca robocze + zmienne), od K3 |

Pamięć programu zaczyna wyzerowana, więc zmienna bez wartości daje 0 jak w interpreterze [G 58].

**Wejścia usług `RT_n`** (adres = 96 + 2n; słowo `RT_n` dostaje ULR od `SSL`, słowo `RT_n + 1` to pułapka gospodarza, w obrazie `STO 508`). Słowa 96–111 leżą w SO poza wejściami P_kl (≤ 31), słowem 35 (pułapka powrotu interpretera), 38 i 57 (SWW) i obszarem rozdzielacza we/wy od 128 [ROZK §7.1]:

| n | Adres | Usługa | Parametry (po `SSL RT_n`) |
|---|---|---|---|
| 0 | 96 | `DRUKUJ (a1) x` całkowite | adres `a1`, adres `x` |
| 1 | 98 | `TEKST` | indeks tekstu w tablicy gospodarza (`Image::texts`) |
| 2 | 100 | `LINIA n` | adres `n` (0 → CR, inaczej wartość bezwzględna NL) |
| 3 | 102 | `SPACJA n` | adres `n` |
| 4 | 104 | `STOP` | 0 = bez etykiety, inaczej indeks + 1 w `Image::stop_labels` |
| 5 | 106 | `KONIEC` | brak |
| 6 | 108 | koniec tekstu programu | brak |
| 7 | 110 | błąd wykonania | indeks opisu w `Image::errors` (komunikat, kod H, wiersz) |

**Konwencja wywołania.** `SSL RT_n`, potem słowa parametrów. Parametr adresowy to słowo z samym adresem (ma postać `SKO adres`, jak parametry ramki [G 355]) i bitami B/P, które gospodarz czyta przez `Cpu::effective_address`; parametr natychmiastowy to liczba. Gospodarz wykrywa LR = `RT_n + 1`, bierze adres rozkazu `SSL` z ULR w słowie `RT_n`, wykonuje usługę i ustawia LR na pierwsze słowo za parametrami (`SSL + 1 + liczba parametrów`). Usługę można później zastąpić podprogramem SAS pod `RT_n` (`WRO RT_n`) bez zmiany kodu wywołującego. Wydruk idzie przez ten sam `Output` i te same funkcje formatowania (`fmt_int`) co w interpreterze. Limit kroków i `AbortCheck` liczą rozkazy emulatora (wejście w pułapkę usługi to też krok); domyślny limit to 4 × limit zdań interpretera.

**Tłumaczenie.** Stos operandów czasu kompilacji (stała, zmienna, miejsce robocze, wartość w A) i najwyżej jedna wartość w A naraz; przed nadpisaniem A wartość jest odkładana `PZA` do miejsca roboczego.
- `+`, `−`: `UMA l; DOA/ODA r`. Minus jednoargumentowy: stała liczona przy kompilacji, reszta `0 − x` (`ODA`).
- `×`: `UMM l; MNM r; SZA ok; (ustaw N); ok) PMM w; UMA w`. Wynik to młodsze 23 bity modułu (M), nadmiar (N), gdy starsze bity (A) są niezerowe.
- `DIV(a,b)`, `MOD(a,b)` natywnie przez `DZD` (dzielna w M, w A sam znak dzielnej); dzielenie przez zero to wynik 0 i nadmiar [G 303]. `/` daje wynik ułamkowy [G 58], więc czeka na K2 (komunikat „nieobsługiwane”).
- N ustawiane jest jawnie: `UMA MAX; DOA MAX` daje przeniesienie z modułu.
- `GDY a > b` / `GDY a = b`: obie strony sprowadzone do +0 (`x + 0`, bo `POB` odróżnia −0 od +0, a maszyna daje −0 w `a − a`), `UMB a; POB b` i trzy skoki `SKO` (mniej, więcej, równo). Porównanie nie liczy różnicy, więc nie ma nadmiaru.
- `DRUKUJ (a1) x, y…`: `a1` i `x` liczone przed każdym wydrukiem jak w interpreterze (§07 8.4); inne postacie (2 i 3 parametry, ułamkowe) to K2.
- `SKOCZ DO`: `SKO`; `NASTEPNY` to przejście dalej.

**Różnice względem interpretera (znane, PO 1.2).** Nadmiar całkowity: maszyna obcina moduł do 23 bitów ze znakiem (`DOA`: 8 388 607 + 8 388 607 → 8 388 606), interpreter zawija dopełnieniowo do 24 bitów (−8 388 606). Wskaźnik nadmiaru jest ustawiany w obu. Decyzja z §6 pkt 1 (przejście interpretera na obcinanie modułu) nie zapadła; do tego czasu program, w którym to wychodzi, jest na liście znanych RÓŻNYCH harnessu z opisem „PO 1.2”. Zera całkowite: maszyna daje −0 (np. `a − a`), więc wynik i wydruk `0` są takie same, a `GDY` normalizuje zero (§6 pkt 2 ograniczony do reprezentacji wewnętrznej).

**Harness różnicowy** (`crates/sako/tests/compile_diff.rs`): każdy przypadek `tests/from-books` (czytnik `sako-testfile`, dane z pliku), `examples/` i własne `crates/sako/tests/compile/*.sako` idzie przez interpreter i kompilator. Klasy: ZGODNE (ten sam wydruk i rodzaj zakończenia), RÓŻNE, NIEOBSŁUGIWANE (kompilator odmówił); POMINIĘTE to programy, których parser odrzuca albo interpreter nie wykonuje (bez wzorca). Test pada na RÓŻNYCH spoza listy `KNOWN_DIFF` (każdy wpis ma opis przyczyny), na wpisie, który już nie różni, i przy liczbie ZGODNYCH poniżej `MIN_AGREE`. Wynik: **ZGODNE 41, RÓŻNE 2 (oba PO 1.2: `g-calkowite #8` i własny `przepelnienie.sako`), NIEOBSŁUGIWANE 98, POMINIĘTE 22** (razem 163). Najczęstsze przyczyny odmów: `BLOK` (31), `DRUKUJ` z formatem ułamkowym (20), `CZYTAJ` (10), przypisanie do zmiennej ułamkowej (9), podprogramy (7), kilka rozdziałów (5). Korpus `from_books` bez zmian: PASS 127, FAIL 15, UNSUPPORTED 0, PARSE-ERROR 10.

**Najpilniejsze dla K2:** ułamkowe zmienne i stałe (`DOZ`/`ODZ`/`MNZ`/`DZZ`, `/`), `DRUKUJ` z 2 i 3 parametrami (usługa z adresem liczby dwusłowowej), konwersje całkowita ↔ ułamkowa, `POWTORZ` z gwiazdkami, `GDY BYL NADMIAR` (N → wskaźnik), `CZYTAJ` zmiennych prostych (usługa z `Input`) i decyzja PO 1.2.
