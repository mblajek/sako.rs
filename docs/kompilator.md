# Kompilator SAKO → ZAM-41: projekt (M9)

Stan: etapy K1 (§8), K2 (§9), K3 (§10), K4 (§11) i K5 (§12–15) zrobione. Skróty linków jak w [interpreter.md](interpreter.md): `06`, `08`, `13`, `ARCH` = [zam-41/architektura.md](zam-41/architektura.md), `ROZK` = [zam-41/rozkazy.md](zam-41/rozkazy.md), `PO` = [pytania-otwarte](sako/pytania-otwarte.md).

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
| od 856 w górę | kod rozdziału (program główny, podprogramy z ramkami [13 §5.1]), potem stałe, miejsca robocze, zmienne proste |
| od góry w dół | bloki programu głównego (algorytm [06 §6.3]: pierwszy zadeklarowany najwyżej), pod nimi tablice i bloki podprogramów rozdziału |
| góra | `PAO : n` z czołówki (pierwsze miejsce niedostępne [G 243, JL 47]), inaczej 32 768 (granica adresu 15-bitowego) |

Tak jest w G 244–245 (kod od dołu, dane od końca obszaru) i tak się **nakładają rozdziały**: każdy zaczyna kod pod tym samym adresem 856 (przy `-k` bez rozdziału startowego dochodzi kilka słów wejścia RN przed nimi), a pole danych kończy się na tej samej górze. Przy wejściu (`KONIEC : n`, `IDZ DO ROZDZIALU`) gospodarza kopiuje obraz rozdziału (kod, stałe, miejsca robocze, zmienne w stanie początkowym) pod 856 i wpisuje tablice rozdziału, jak `enter_chapter` w interpreterze [G 215]. Bloków programu głównego nie rusza: te same deklaracje w kolejności dają te same adresy w każdym rozdziale, więc wartości przechodzą [G 216, 06 §6.5]. Wielkość części wspólnej (`pool_top`) to największy zestaw bloków programu głównego wśród rozdziałów, jak w interpreterze; tablice i bloki podprogramów danego rozdziału leżą tuż pod nią. Pozostałe różnice względem interpretera: adresy bezwzględne (`ADR(x)-ADR(y)` w obrębie bloku się zgadza) i odległość między blokiem programu głównego a blokiem podprogramu.

**Kontrola rozmiaru jest dla każdego rozdziału osobno**: koniec jego zmiennych (856 + kod + stałe + miejsca robocze + zmienne) musi być nie wyżej niż początek jego pola danych (bloki programu głównego + własne tablice i bloki). Przekroczenie w którymkolwiek rozdziale to błąd translacji 99 „program nie zmieści się w zadanej PAO” [G 379] z podziałem dla *każdego* rozdziału: kod, stałe, miejsca robocze, zmienne, bloki (program główny + rozdział), razem z dostępnych i `wolne`/`BRAK`. Suma rozdziałów nie ma znaczenia. Listing `--sas` jest podzielony na rozdziały (nagłówek `===== rozdział n`), też przy odmowie. W `SAKOEXE2` każdy rozdział ma własny obraz (`SKIM` v2).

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

1. **Nadmiar całkowity (PO 1.2).** Interpreter zawija wynik dopełnieniowo do 24 bitów (`Wrap24`). Maszyna wg KO obcina moduł od strony najstarszych bitów i zostawia znak [ROZK §1.1, `DOA`]: 8 388 607 + 1 daje 0 (moduł 2^23 mod 2^23), a nie słowo `-0`/`-8 388 608` jak przy zawinięciu dopełnieniowym. PO 1.2 wskazywał KO jako źródło rozstrzygnięcia. **Rozstrzygnięte:** interpreter obcina moduł (`TruncateMagnitude`), [wniosek] co do translatora.
2. **Znak zera całkowitego.** Maszyna daje −0 wg reguł [ROZK §1.3]; interpreter normalizuje wyniki do +0. To wpływa najwyżej na wydruk `-0` i wymaga decyzji, jak `DRUKUJ` pokazuje −0 całkowite.
3. **Mnożenie całkowite:** który fragment iloczynu `MNM` jest wynikiem SAKO i kiedy jest nadmiar (naturalnie: M z modułem iloczynu mod 2^23, nadmiar gdy moduł A ≠ 0) [wniosek].

## 7. Etapy

| Etap | Zakres | Odbiór |
|---|---|---|
| K1 **[zrobiony, §8]** | szkielet: moduł `compile/`, generator do SAS-owej postaci symbolicznej, konsolidacja i obraz, usługi `RT_n`, `sako -k`, `--sas`; całkowite wyrażenia, przypisanie, `DRUKUJ` całkowite, `TEKST`, `LINIA`, `SPACJA`, `SKOCZ DO`, `GDY`, `STOP`, `KONIEC`; harness różnicowy | pierwsze programy korpusu zgodne |
| K2 **[zrobiony, §9]** | ułamkowe, konwersje, funkcje standardowe (usługi), `POWTORZ` z gwiazdkami, `GDY BYL NADMIAR`, `GDY KLUCZ` | większość programów bez bloków i podprogramów |
| K3 **[zrobiony, §10]** | bloki, `TABLICA`, `STRUKTURA`, `CZYTAJ`/`DRUKUJ` bloków, przypisanie wielokrotne, zdania logiczne | JL 2–8 |
| K4 **[zrobiony, §11]** | podprogramy, funkcje, funkcje formalne, `PODSTAW`, wstawki SAS bez kopiowania, `SUM`/`ILN` | JL 9–11, SB |
| K5 **[zrobiony, §12–15]** | rozdziały, bęben, taśmy, `CZYTAJ`, POST MORTEM, zdania warunkowe, wielokrotne `PROGRAM`, zdania logiczne jako rozkazy, plik wykonywalny `-z -k` | cały korpus |

## 8. Stan K1

Kod: `crates/sako/src/compile/` (`mod.rs`, `asm.rs`, `gen.rs`, `rt.rs`), widok analizy interpretera `interp/k1.rs`. CLI: `sako -k prog.sako`, `sako --sas listing.sas prog.sako` (`--sas` włącza `-k`). Rdzeń: `compile::compile(&Program) -> Result<Image, RunError>`, `compile::run(&Image, input, out, &RunConfig) -> Result<Termination, RunError>`, `compile::run_machine` (zwraca też rejestry i pamięć do testów), `runner::run_program` z `RunSettings::compiled = true`, `runner::compile_source` (listing).

**Potok.** `compile` buduje `Interp::new(&program)`, więc błędy analizy statycznej (typy, etykiety, deklaracje) są te same co w interpreterze. Generator czyta z interpretera tylko przez `Interp::k1_view`: postać pośrednią wyrażeń (`Op` jako `K1Op`), sloty zmiennych, cele przypisań, etykiety i zakres programu głównego. Zdanie lub działanie spoza podzbioru to `ErrorKind::Unsupported` z tekstem „nieobsługiwane przez kompilator (K1): …”. Program z podprogramami, kilkoma rozdziałami, `PROBLEM` z wieloma wykonaniami albo `KONIEC : n` wskazującym inny rozdział też jest odrzucany.

**Postać symboliczna** (`asm.rs`): `Program` to ciąg pozycji `Item` (etykieta, znacznik wiersza źródła, rozkaz `ope adres [+] [*]`, słowo parametru z adresem, słowo danych). Adres to symbol z przesunięciem (`Operand`): etykieta, zmienna prosta, stała z puli, miejsce robocze, wejście usługi `RT_n`, adres bezwzględny. `Program::link` układa pamięć i podstawia adresy, `Program::listing` drukuje listing SAS.

**Układ pamięci obrazu:**

| Adresy | Zawartość |
|---|---|
| 0–855 | obszar SO jak w interpreterze (`init_so_area`), ale wektory 4 i 5 to `STO 504`/`STO 505` (K1 nie ma działań ułamkowych); wejścia usług od K3 w 58–97 |
| 856… | kod programu głównego, od pierwszego zdania; na końcu `RT_KONIEC` albo `RT_KONIEC_TEKSTU` |
| za kodem | pula stałych (bez powtórzeń), miejsca robocze (stos wartości pośrednich wyrażeń), zmienne proste (jedno słowo każda, kolejność slotów interpretera, stałe adresy) |
| dalej | pole bloków: w K1 puste. Układ bloków ma być jak w interpreterze (`shift` = 856 + kod + stałe + miejsca robocze + zmienne), od K3 |

Pamięć programu zaczyna wyzerowana, więc zmienna bez wartości daje 0 jak w interpreterze [G 58].

**Wejścia usług `RT_n`** (adres = 58 + 2n od K3, w K1 i K2 było 96 + 2n; słowo `RT_n` dostaje ULR od `SSL`, słowo `RT_n + 1` to pułapka gospodarza, w obrazie `STO 508`). Słowa 58–97 (K3; w K1 96–111) leżą w SO poza wejściami P_kl (≤ 31), słowem 35 (pułapka powrotu interpretera), 38 i 57 (SWW) i obszarem rozdzielacza we/wy od 128 [ROZK §7.1]:

| n | Adres | Usługa | Parametry (po `SSL RT_n`) |
|---|---|---|---|
| 0 | 58 | `DRUKUJ (a1) x` całkowite | adres `a1`, adres `x` |
| 1 | 60 | `TEKST` | indeks tekstu w tablicy gospodarza (`Image::texts`) |
| 2 | 62 | `LINIA n` | adres `n` (0 → CR, inaczej wartość bezwzględna NL) |
| 3 | 64 | `SPACJA n` | adres `n` |
| 4 | 66 | `STOP` | 0 = bez etykiety, inaczej indeks + 1 w `Image::stop_labels` |
| 5 | 68 | `KONIEC` | brak |
| 6 | 70 | koniec tekstu programu | brak |
| 7 | 72 | błąd wykonania | indeks opisu w `Image::errors` (komunikat, kod H, wiersz) |

**Konwencja wywołania.** `SSL RT_n`, potem słowa parametrów. Parametr adresowy to słowo z samym adresem (ma postać `SKO adres`, jak parametry ramki [G 355]) i bitami B/P, które gospodarz czyta przez `Cpu::effective_address`; parametr natychmiastowy to liczba. Gospodarz wykrywa LR = `RT_n + 1`, bierze adres rozkazu `SSL` z ULR w słowie `RT_n`, wykonuje usługę i ustawia LR na pierwsze słowo za parametrami (`SSL + 1 + liczba parametrów`). Usługę można później zastąpić podprogramem SAS pod `RT_n` (`WRO RT_n`) bez zmiany kodu wywołującego. Wydruk idzie przez ten sam `Output` i te same funkcje formatowania (`fmt_int`) co w interpreterze. Limit kroków i `AbortCheck` liczą rozkazy emulatora (wejście w pułapkę usługi to też krok); domyślny limit to 4 × limit zdań interpretera.

**Tłumaczenie.** Stos operandów czasu kompilacji (stała, zmienna, miejsce robocze, wartość w A) i najwyżej jedna wartość w A naraz; przed nadpisaniem A wartość jest odkładana `PZA` do miejsca roboczego.
- `+`, `−`: `UMA l; DOA/ODA r`. Minus jednoargumentowy: stała liczona przy kompilacji, reszta `0 − x` (`ODA`).
- `×`: `UMM l; MNM r; SZA ok; (ustaw N); ok) PMM w; UMA w`. Wynik to młodsze 23 bity modułu (M), nadmiar (N), gdy starsze bity (A) są niezerowe.
- `DIV(a,b)`, `MOD(a,b)` natywnie przez `DZD` (dzielna w M, w A sam znak dzielnej); dzielenie przez zero to wynik 0 i nadmiar [G 303]. `/` daje wynik ułamkowy [G 58], więc czeka na K2 (komunikat „nieobsługiwane”).
- N ustawiane jest jawnie: `UMA MAX; DOA MAX` daje przeniesienie z modułu.
- `GDY a > b` / `GDY a = b`: obie strony sprowadzone do +0 (`x + 0`, bo `POB` odróżnia −0 od +0, a maszyna daje −0 w `a − a`), `UMB a; POB b` i trzy skoki `SKO` (mniej, więcej, równo). Porównanie nie liczy różnicy, więc nie ma nadmiaru.
- `DRUKUJ (a1) x, y…`: `a1` i `x` liczone przed każdym wydrukiem jak w interpreterze (§07 8.4); inne postacie (2 i 3 parametry, ułamkowe) to K2.
- `SKOCZ DO`: `SKO`; `NASTEPNY` to przejście dalej.

**Różnice względem interpretera (znane, PO 1.2).** Nadmiar całkowity: maszyna obcina moduł do 23 bitów ze znakiem (`DOA`: 8 388 607 + 8 388 607 → 8 388 606), interpreter zawija dopełnieniowo do 24 bitów (−8 388 606). Wskaźnik nadmiaru jest ustawiany w obu. Decyzja z §6 pkt 1 zapadła: interpreter obcina moduł tak samo (PO 1.2), więc lista znanych RÓŻNYCH jest pusta. Zera całkowite: maszyna daje −0 (np. `a − a`), więc wynik i wydruk `0` są takie same, a `GDY` normalizuje zero (§6 pkt 2 ograniczony do reprezentacji wewnętrznej).

**Harness różnicowy** (`crates/sako/tests/compile_diff.rs`): każdy przypadek `tests/from-books` (czytnik `sako-testfile`, dane z pliku), `examples/` i własne `crates/sako/tests/compile/*.sako` idzie przez interpreter i kompilator. Klasy: ZGODNE (ten sam wydruk i rodzaj zakończenia), RÓŻNE, NIEOBSŁUGIWANE (kompilator odmówił); POMINIĘTE to programy, których parser odrzuca albo interpreter nie wykonuje (bez wzorca). Test pada na RÓŻNYCH spoza listy `KNOWN_DIFF` (każdy wpis ma opis przyczyny), na wpisie, który już nie różni, i przy liczbie ZGODNYCH poniżej `MIN_AGREE`. Wynik: **ZGODNE 41, RÓŻNE 2 (oba PO 1.2: `g-calkowite #8` i własny `przepelnienie.sako`), NIEOBSŁUGIWANE 98, POMINIĘTE 22** (razem 163). Najczęstsze przyczyny odmów: `BLOK` (31), `DRUKUJ` z formatem ułamkowym (20), `CZYTAJ` (10), przypisanie do zmiennej ułamkowej (9), podprogramy (7), kilka rozdziałów (5). Korpus `from_books` bez zmian: PASS 127, FAIL 15, UNSUPPORTED 0, PARSE-ERROR 10.

**Najpilniejsze dla K2:** ułamkowe zmienne i stałe (`DOZ`/`ODZ`/`MNZ`/`DZZ`, `/`), `DRUKUJ` z 2 i 3 parametrami (usługa z adresem liczby dwusłowowej), konwersje całkowita ↔ ułamkowa, `POWTORZ` z gwiazdkami, `GDY BYL NADMIAR` (N → wskaźnik), `CZYTAJ` zmiennych prostych (usługa z `Input`) i decyzja PO 1.2.

## 9. Stan K2

Kod: `compile/gen.rs` (generator), `rt.rs` (usługi), `asm.rs` (układ, stałe dwusłowowe). Działania, konwersje i funkcje standardowe liczy wspólny kod `interp/arith.rs` (`Env`, `binary`, `convert`, `std_eval`), którego używa też interpreter, więc wynik jest identyczny z konstrukcji.

**Układ.** Zmienna całkowita ma 1 słowo, ułamkowa 2 (`UAM`/`PAM`). Miejsce robocze ma zawsze 2 słowa (`W + 2i`). Pula stałych ma pary słów dla stałych ułamkowych. `NIWELUJ NADMIARY` i `KLUCZE` z czołówki trafiają do `Image::mode`/`header_keys`; klucze domyślne to `RunConfig::keys` (bit n = klucz n).

**Tłumaczenie.**
- Ułamkowe: `DOZ`/`ODZ`/`MNZ`/`DZZ` natywnie, dwie stałe są liczone przy kompilacji (o ile bez błędu). `/` zawsze daje wynik ułamkowy [G 58]. Minus: `0 − x` (`ODZ`). Moduł: `MNL` zdejmuje znak z pierwszego słowa.
- Wektory 4 i 5 przechwytuje gospodarz: LR = 4/5 po `DOZ`… daje błąd `ZN`/`ZP`/`ZZ` (przyczyna 77) z wierszem rozkazu; `NIWELUJ NADMIARY: TAK` to `Cpu::mode = Saturate` (maszyna nie skacze).
- Konwersje: stała przy kompilacji, reszta usługami `Itof`/`Ftoi` (natywne `NOR`/`WBM` nie daje bitowo tych samych słów: `NOR` koryguje B o `45 − rob`, wykładnik liczby całkowitej wymaga `rob + 1`). `Ftoi` ustawia N przy nadmiarze.
- Potęga: ułamkowa do stałej 1…3 przez `MNZ` (te same mnożenia co `pow_int`), reszta usługą `Std` (kod `STD_POW`).
- `GDY`: całkowite `POB` (bez normalizacji, gdy jedna strona to stała ≠ 0), z zerem `SZA`/`SMA`; ułamkowe z zerem `SZA`/`SMA` na pierwszym słowie, inaczej usługa `Fcmp` (trójgałęziowa jak `POB`). `GDY BYL NADMIAR`: `PZN`. `GDY KLUCZ k`: `CKA; MNL maska; SZA` (numer musi być stały). `SKOCZ WEDLUG`: `PPB`/`PEB` (zakres), `SKO tab +` z B = numer, tablica `SKO`.
- `POWTORZ` [05 §6, exec]: zdanie z gwiazdkami ma wejścia `S<i>` (przejście: wszystkie inicjalizacje), `J<i>`/etykieta (skok: tylko po etykiecie) i etykiety powrotu `P<p>` tuż za `i = j` pętli `p`. Test po ciele: całkowite `i = l` (`POB`), ułamkowe `|k/2| > |i − l|`; krok `i + k`, powrót `SKO P<p>`. Skok do wnętrza zasięgu z zewnątrz jest znany przy kompilacji i idzie na wywołanie błędu (jak interpreter).
- Nieobsługiwane nadal: bloki, podprogramy, `SUM`/`ILN`, `CHR`/`BTM`, `GDY KLUCZ` z wyrażeniem, `CZYTAJ` bloków, rozdziały, taśmy, bęben.

**Nowe usługi** (wejścia od K3 w 58–97; parametr adresowy to słowo z adresem):

| n | Adres | Usługa | Parametry | Wynik |
|---|---|---|---|---|
| 8 | 74 | `Itof` | adres całkowitej, adres wyniku (2 słowa) | zapis wyniku |
| 9 | 76 | `Ftoi` | adres ułamkowej | A = zaokrąglona całkowita (`NEG_HALF`), N przy nadmiarze |
| 10 | 78 | `Fcmp` | adres a, adres b; za nimi `SKO <`, `SKO >`, `SKO =` | powrót na jedno z trzech `SKO` |
| 11 | 80 | `DrukujFlt` | opis (bity 0–7: liczba parametrów 2/3, bit 8: x całkowite), adresy a1 a2 a3 x | wydruk jak `print_value` interpretera |
| 12 | 82 | `Czytaj` | 1 = całkowita / 0 = ułamkowa, adres zmiennej | zapis; błąd miękki `BC` jak interpreter |
| 13 | 84 | `Std` | opis (bity 0–7 kod funkcji z `STD_FUNCS` albo `STD_POW`, 8–15 argc, 16–23 maska argumentów całkowitych), adres wyniku, argumenty | zapis wyniku; N przy nadmiarze, błędy miękkie w `Machine::soft` |

**Przykład pętli** (`*) S=S+I / POWTORZ : I = 1(1)8000000`; `sako --sas`):

```
P3)     UMA S
        DOA I
        PZA S
        UMB I                     /* test: i = limit */
        POB K3
        SKO PS1
        SKO PS1
        SKO S4
PS1)    UMA I                     /* krok i + 1 */
        DOA K2
        PZA I
        SKO P3
```

**Wynik harnessu:** ZGODNE 92, RÓŻNE 0, NIEOBSŁUGIWANE 60, POMINIĘTE 22. Najczęstsze odmowy: `BLOK` 32, podprogramy 7, kilka rozdziałów 5.

**Czasy** (`--limit S:0`, release): `k1.sako` interpreter 0,65 s, `-k` 0,58 s (K1: 0,96 s); `b1` 0,39 s / 0,78 s; `b2` 0,18 s / 0,25 s; `b3` (bloki) nieobsługiwane. Zmiany jakości kodu: `ZAM` zamiast `PMM`+`UMA` w `×` i `DIV`, `ZBA` zamiast zapisu do pamięci przy normalizacji porównań, porównania z zerem bez odejmowania. `PZA` zeruje A, więc `PZA X` + `UMA X` nie da się zastąpić pominięciem ładowania.

**Najpilniejsze dla K3:** bloki i `TABLICA` (32 odmowy), adresowanie `UMA baza +` z B, `CZYTAJ`/`DRUKUJ` bloków, przypisanie wielokrotne.

## 10. Stan K3

Kod: `compile/gen/blocks.rs` (bloki, `STRUKTURA`, przypisanie wielokrotne, `CZYTAJ`/`DRUKUJ` bloków, zdania logiczne), `asm.rs` (pole bloków, dane początkowe, stałe-adresy, śledzenie B), `rt.rs` (nowe usługi), `interp/k1.rs` (układ bloków z interpretera: `K1Block`, `K1View::{blocks, pool_len, pool_top, tables, zero_flt}`). Interpreter przekazał kompilatorowi wspólny kod: `read_block_values` (dane `CZYTAJ : *A`) i `logic_eval` (zdania logiczne); zachowanie bez zmian.

**Układ pamięci.** Pole bloków leży na końcu obrazu: `[kod][stałe][stałe-adresy][miejsca robocze][zmienne][pole bloków]` (`Layout::pool_base`, `Sym::Pool(rel)`). Układ wewnątrz pola jest ten sam co w interpreterze (adresy względne z `Interp`, §3.4 `interpreter.md`), więc aliasy z G 70 działają (`K(4)` niszczy `J(0)`, `L(2,2)` ≡ `K(2)`). Różni się tylko adres bezwzględny: `ADR(A)` to adres w obrazie (po kodzie), nie `856 + …` jak w interpreterze; różnice `ADR(x) − ADR(y)` są te same. `TABLICA` i zero kanoniczne bloków ułamkowych są w obrazie od początku (obraz = stan po wejściu do rozdziału [G 215]). Pole większe niż pamięć adresowalna (adres i B mają 15 bitów) to `Unsupported`.

**Elementy.** Pozycja liczona wierszami [06 §3.6]: `((i0·d1 + i1)·d2 + i2)…` bez nadmiaru (`UMM`/`MNM`/`ZAM`, `DOA`); stałe indeksy dają stały adres (operand w pamięci, bez B). Zmienny indeks idzie do B (`UMB i`, z A: `ZBA`), potem `UMA baza +` (całkowite) albo `UAD baza +` (ułamkowe, podwójne B, ROZK §2); zapis `PZA`/`PAD baza +`. Pozycja jest liczona przed wartością prawej strony i, gdy trzeba (wartość używa A), odkładana do miejsca roboczego. Asembler pomija powtórny `UMB x`, gdy B już ma wartość `x` (etykieta, usługa i zapis do `x` czyszczą pamięć B). Element przy dostępie poza obraz daje błąd 511 (`Stop::Memory`, jak interpreter); stały adres poza polem daje wywołanie błędu przy kompilacji. Indeks ujemny nie jest kontrolowany [G 70]: w obrębie pola trafia w sąsiedni blok jak w interpreterze, poniżej pola kod czyta słowa zmiennych obrazu, a interpreter obszar SO (`KNOWN_DIFF`: `bloki_ujemny_poza`).

**Listing** (`E(I) = E(I) + 1.5`, blok ułamkowy `E`):

```
        UMB I                     /* 8 */
        UAD E_B +
        DOZ K2
        PAD E_B +
```

**`STRUKTURA`.** Blok ze zdaniem `STRUKTURA` ma w pamięci po jednym słowie na wymiar (zmienne `A_1`, `A_2`…, wartości początkowe z `BLOK`; liczba słów = największa liczba wymiarów z `BLOK` i `STRUKTURA`, nadmiarowe słowa mają 1, więc `ELM` to iloczyn słów). Każdy dostęp do takiego bloku liczy pozycję z tych słów, zdanie wywołuje usługę `Struktura` (kontrola zakresu i granicy pola [G 82] jak w interpreterze). Różnica: interpreter wybiera wymiary po tekstowo ostatnim *wykonanym* zdaniu `STRUKTURA` przed zdaniem, kompilat po ostatnim wykonanym w czasie (skok wstecz przez późniejsze zdanie widzi nowszy kształt), a indeks poza bieżącą rangą (błąd 24 w interpreterze) liczy według słów.

**Przypisanie wielokrotne** `A(l1,=i2,…) = w`: zagnieżdżone pętle zmiennych kontrolujących od zakresu do 0 (zakres z `BLOK` albo słowa `STRUKTURA`), wyrażenia indeksowe liczone na głębokości jak w interpreterze i trzymane w miejscach roboczych. **Zdania:** `A` bez indeksów to element zerowy (operand w pamięci), `ELM` stałe albo iloczyn słów wymiarów, `ADR` stała-adres w puli.

**Nowe usługi** (adres = 58 + 2n; parametr adresowy to słowo z adresem):

| n | Adres | Usługa | Parametry |
|---|---|---|---|
| 14 | 86 | `CzytajBlok` (`CZYTAJ [OKTALNIE] *A`) | opis (bit 0 całkowity, bit 1 oktalnie, bity 8–15 liczba wymiarów n), adres bloku, n adresów wymiarów |
| 15 | 88 | `Struktura` | opis (n zakresów, m słów wymiarów), indeks w `Image::structs`, n adresów zakresów, m adresów wymiarów |
| 16 | 90 | `CzytajWiersz` | adres bloku |
| 17 | 92 | `DrukujWiersz` | adres bloku |
| 18 | 94 | `DrukujOkt` | 1 = całkowite, adres x |
| 19 | 96 | `Logika` (zdanie logiczne `a [ w`) | opis (indeks w `Image::logics`, bit 23 cel całkowity), adres celu, adresy zmiennych w kolejności występowania |

`Czytaj` dostało bit 1 (oktalnie). Wejścia usług przesunięto z 96… na 58… (20 usług nie mieści się w 96–123, wolne słowa SO to 39–56 i 58–95 [ROZK §7.1]). `STRONA` i `TEKST WIERSZY` to usługa `Tekst` z gotowym tekstem. Odmowy nie zmieniły się dla: podprogramów, rozdziałów, `SUM`/`ILN`, bębna i taśm, wstawek SAS, zdań warunkowych.

**Wynik harnessu:** ZGODNE 145, RÓŻNE 1 (znane: `bloki_ujemny_poza`), NIEOBSŁUGIWANE 20, POMINIĘTE 22 (razem 188; własne programy K3: `tests/compile/bloki_*.sako`). Odmowy: podprogramy 7, rozdziały 5, `PISZ NA BEBEN` 3, zdania warunkowe 2, `KONIEC : n` w innym rozdziale 1, `PROBLEM` z wieloma wykonaniami 1, wstawka SAS 1.

**Czasy** (`--limit S:0`, release): `b3` (blok 1000, 1 mln przypisań `A(I)=A(I)+I+J`) interpreter 0,10 s, `-k` 0,085 s; `b1` 0,41 s / 0,73 s; `k1` 0,62 s / 0,51 s.

**Najpilniejsze dla K4:** podprogramy i ramki [G 354–356] (7 odmów), bloki jako argumenty (`SKO baza +`, wymiary przez nazwę), funkcje formalne, `SUM`/`ILN` (pętla po elementach), wstawki SAS z adresami zmiennych obrazu; później rozdziały (5) i bęben (3).

## 11. Stan K4

Kod: `compile/gen/calls.rs` (ramki, wywołania, wyniki, funkcje formalne, `PODSTAW`, wstawki SAS, `SUM`/`ILN`), `gen.rs` (jednostki: `gen_unit`, `UnitGen`), `gen/blocks.rs` (bloki formalne), `asm.rs` (`Item::Sas`, `Param::Ind`, stałe-adresy z bitem B), `rt.rs` (makra elementarne, `Struktura` bloku formalnego), `interp/k1.rs` (`k1_views`: po jednym `K1View` na jednostkę rozdziału, `K1Call`, `K1Formal`, `K1Sum`). Interpreter bez zmian zachowania (dodane tylko widoki i eksport `is_dbl_function`, `elem_result`).

**Jednostki i pamięć.** Każda jednostka (program główny, podprogram) ma własne zmienne o stałych adresach (jedna statyczna ramka [08 §4.8]: wartości trwają między wywołaniami jak w interpreterze), własne bloki (pole bloków wspólne, układ z interpretera) i **własne miejsca robocze** (baza `work_base` rośnie po jednostkach), bo wywołanie w środku wyrażenia nie może zniszczyć wartości pośrednich wołającego. Kod jednostek idzie po kolei: program główny, podprogramy w kolejności tekstu; spadnięcie z podprogramu bez `WROC` albo z programu głównego w nagłówek `PODPROGRAM` to błąd wykonania [G 197–198].

**Ramka G 354** leży w kodzie podprogramu, a wołający pisze do niej wprost:

```
ID')    0                  /* słowo na adres powrotu: SSL ID' zapisuje tu ULR */
        SKO ID' + 6        /* SKO * + n: omija parametry (2 słowa × (argumenty + wyniki) + 2) */
        0, 0               /* parametr 0 (argument), potem następne, na końcu wyniki */
```

Parametr formalny prosty **jest** słowem ramki (nie ma osobnej kopii): wołający zapisuje wartość (1 słowo całkowita, 2 ułamkowa). Blok: słowo 0 pary to `SKO baza +` (bit B, wskaźnik; element `UMB i; UMA ptr *`: bit pośredniości instrukcji, B dodaje słowo-wskaźnik, dla `UAD` podwójnie), a wymiary w osobnych słowach jednostki (rząd = największa liczba indeksów użyta w podprogramie dla bloku, 1…4; wymiary od rzędu w górę wchodzą do wymiaru zerowego, więc `ELM` zostaje iloczynem). Funkcja: słowa `E'` i `E"` (zwykłe adresy `F'` i adres listy wyników `F' + 2 + 2·argumentów`; dla funkcji języka podstawionej przez nazwę dwuwyrazowy adres zastępczy w obrazie). Wartość funkcji: słowa `RV` (2) i znacznik `RF` (0 brak, 1 całkowita, 2 ułamkowa) ustawiane przez `n ( ) = a`; `WROC` ładuje `UAM RV` i robi `WRO F'`, więc wartość wraca w A albo A,M [G 356]. Podprogram z wstawką SAS bez listy wyników zwraca wartość z A/AM bez znacznika (jak interpreter).

**Wywołanie i powrót** (`(R) = ID(X)` z `call.sako`):

```
        UMA X
        PZA ID' + 2          /* argument do ramki */
        SSL ID'              /* ULR → ID', skok na ID' + 1 → SKO za parametry */
        UMA ID_R_OK          /* wynik prosty: czy ustawiony (G 194) */
        SZA ERR1             /* nie → błąd */
        UMA ID' + 4          /* kopia wyniku po powrocie */
        PZA R
   ...
ID')    0 / SKO ID' + 6 / 0 0 0 0
        UMA K5 / PZA ID_R_OK / PZA ID' + 4   /* wejście: wyniki "bez wartości", zerowane */
        ...
        WRO ID'              /* WROC */
```

**Kontrole (te same kody co interpreter, błędy translatora 20/23/30/98 jako `RtError::translator`).** Rekurencja: tylko jednostki, które graf wywołań (wprost, przez funkcje formalne i `PODSTAW`) prowadzi do nich samych, mają słowo `AKT` (sprawdzane przed zapisem do ramki, ustawiane przed `SSL`, zdejmowane przez `UMB 0; PMB` po powrocie, żeby nie ruszać A i M); reszta nic nie płaci. Niezgodność rodzaju argumentu, bloku i wartości funkcji (`STRICT_TYPES`) znana jest przy kompilacji (błąd wykonania w miejscu wywołania), wartość funkcji sprawdza się po powrocie przez znacznik (`UMB RF; POB k` i dwa skoki na ścieżkę wolną na końcu jednostki, która rozróżnia „brak wartości” i „zły rodzaj”). Wynik prosty bez przypisania: znacznik `*_OK` ustawiany przy każdym zapisie do wyniku (`store_var`, `CZYTAJ`, zdanie logiczne, `SUM`, wstawka SAS z nazwą wyniku).

**Funkcje formalne.** Wywołanie `E(x)` wybiera cel po adresie `E'` (`UMB E'; POB adres`) spośród funkcji przekazywanych gdzieś w programie przez nazwę (podprogramy i funkcje języka; zbiór liczony przy kompilacji), każdy cel ma własny ciąg zapisu argumentów i `SSL`. Brak podstawienia to błąd wykonania. `PODSTAW` i formuła operacyjna to to samo bez `SSL` i z kopiowaniem wyników. Funkcja formalna jako cel formuły/`PODSTAW`, funkcje dwuprecyzyjne, `CHR`/`BTM` i funkcje języka ze zmienną liczbą argumentów podstawione przez nazwę: `Unsupported` albo błąd wykonania w miejscu wywołania.

**Wstawki SAS.** `Item::Sas`: kod wstawki (asembler `sas/`) składany przy konsolidacji pod adresem, który ma w obrazie; nazwy z listy dostają prawdziwe adresy (zmienna obrazu, `Pool + rel` bloku, słowo pary w ramce dla nazw formalnych: `A - 2`, `A - 4` jak w G 356). Nie ma kopiowania do/z komórek, wskaźnik nadmiaru N i klucze to stan procesora. Makra elementarne (`SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN`) to usługa gospodarza w `rt::exec_macro` (te same funkcje `num::elem` i `elem_result` co interpreter). Przykład G 356 (SIN) i funkcje w SAS z `tests_sas.rs`: `tests/compile/k4_sas_*.sako`.

**`SUM`/`ILN`.** `s = W(N); pętla: I − 1 … 0` z dwiema kopiami kodu `W` (pierwszy składnik przed pętlą, bo element neutralny zastępuje pierwszy składnik); po wykonaniu `I = 0`, ujemne `N` i zmienna nie całkowita to błąd wykonania.

**Znane różnice względem interpretera** (`KNOWN_DIFF` i dalsze):
- adres `E'` funkcji SIN w przykładzie G 356: obraz ma własny adres zastępczy (`k4_sas_sin.sako`);
- blok formalny ma `MAX 4` wymiary widoku, nadmiarowe wchodzą do zerowego; za mało indeksów lub za dużo względem rzędu *aktualnego* bloku nie daje błędu 24, tylko liczy z wymiarem 1 (interpreter zgłasza 24);
- wyniki proste mają znacznik ustawiany przy zapisach znanych generatorowi; nazwa użyta tylko jako wynik formuły (bez innych użyć w jednostce) dostaje osobne słowo i typ ułamkowy;
- skok SAS poza wstawkę i wejście do SO nie są przechwytywane jak w interpreterze (maszyna wykonuje to, co tam jest);
- `STRUKTURA` bloku formalnego: kompilat zapamiętuje wymiary z ostatniego *wykonanego* zdania (jak w §10).

**Wynik harnessu:** ZGODNE 163, RÓŻNE 2 (oba znane: `bloki_ujemny_poza`, `k4_sas_sin`), NIEOBSŁUGIWANE 13 (rozdziały 5, `PISZ NA BEBEN` 3, zdania warunkowe 2, `KONIEC : n` 1, `POWTORZ` ze zmienną niebędącą prostą 1, `PROBLEM` z wieloma wykonaniami 1), POMINIĘTE 23. Własne programy K4: `tests/compile/k4_*.sako` (proste, bloki, wyniki, funkcje formalne i `PODSTAW`, rekurencja, brak wartości, rodzaj wartości, SAS, `SUM`/`ILN`). Korpus `from_books`: 127/15/0/10 bez zmian.

**Czasy** (`--limit S:0`, release, bez narzutu kontenera): `rnd.sako` interpreter 0,067 s, `-k` 0,061 s; `hash.sako` 0,517 s / 0,501 s (dominuje usługa `Logika`); `call.sako` 0,038 s / 0,024 s; `fcall.sako` 0,026 s / 0,024 s.

**Najpilniejsze dla K5:** rozdziały i `IDZ DO ROZDZIALU` (5 odmów, obraz kodu wymieniany przy wejściu), bęben (3), zdania warunkowe, `-z -k` (plik wykonywalny); usługa `Logika` jako kod (`hash.sako`), a poza tym wspólny rząd bloków formalnych bez kompromisu (słowo rzędu u wołającego).

## 12. Stan K5

Kod: `compile/gen/host.rs` (bęben, taśmy, `CHR`/`BTM`, `IDZ DO ROZDZIALU`), `gen/logic.rs` (zdania logiczne), `gen.rs` (`chapter`, rozdziały po kolei), `rt.rs` (`Host`, `run_host`, usługi), `image_io.rs` (obraz ↔ bajty), `interp/tape.rs` (`ReelSet`, wspólny z interpreterem). Interpreter bez zmian zachowania (korpus `from_books` 127/15/0/10).

**Rozdziały.** Nakładają się w pamięci (§3): `Image::chapters` ma dla każdego obraz (`base`, `image`: kod, stałe, miejsca robocze, zmienne), tablicę wierszy i makra wstawek SAS oraz dane `TABLICA`/zero ułamkowe. Wejście (start, `IDZ DO ROZDZIALU`) kopiuje obraz pod `base` (regeneracja [G 215]), wpisuje tablice; bloki programu głównego zostają [G 216]. Brak rozdziału o danym numerze to błąd `RN` (także `KONIEC : n`). Zmienna ułamkowa bez wartości ma w obrazie zero kanoniczne (bęben i taśma dostają te same słowa co z interpretera).

**`Host`** (`rt.rs`): bęben (`Vec<u32>`), `ReelSet` (taśmy i magazyn szpul), konsola, bieżący rozdział, kursor bębna. `run_host` wykonuje wszystkie wykonania `PROGRAM` (pamięć od nowa, bęben i taśmy zostają), rozdziały i POST MORTEM (`RunConfig::postmortem`; zmienna bez przypisania w programie głównym jest pomijana, przybliżenie statyczne). `runner::run_image` to wspólna ścieżka `-k` i `SAKOEXE2`: bęben w pliku z blokadą, taśmy i klucze ustawia CLI jak dla interpretera. Harness porównuje też końcowy bęben i kody błędów miękkich.

**Nowe usługi** (RT_COUNT = 23, adres 58 + 2n): 19 `Obrot` (zastąpiła `Logika`), 20 `Beben` (opis: operacja 0 ustaw kursor / 1 zapis / 2 odczyt, typ, blok, liczba parametrów), 21 `Tasma` (operacje `TAPE_*`: `OTWORZ`, `ZAPISZ` (numer bloku w A), `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN`, `CHR`, `BTM` (wynik w A)), 22 `Rozdzial`. Elementy bloków z indeksem zmiennym idą przez miejsce robocze i B (jak `CZYTAJ`).

**Pozostałe.** Zdania warunkowe: pomijane bez `URUCHAMIANIE` (etykiety zostają). `POWTORZ` ze zmienną sterującą będącą zerowym elementem bloku. Formuła operacyjna i `PODSTAW` przez funkcję formalną (wybór celu po `E'` jak przy wywołaniu w wyrażeniu). `CHR`/`BTM` w wyrażeniach.

**Wynik harnessu:** ZGODNE 190, RÓŻNE 1 (znane: `k4_sas_sin`; `bloki_ujemny_poza` zgadza się od nakładania rozdziałów), NIEOBSŁUGIWANE 0. Własne programy: `tests/compile/k5_*.sako`.

## 13. Plik wykonywalny `-z -k` (`SAKOEXE2`)

`sako -z PLIK -k prog.sako` tłumaczy program przy budowie (błąd translacji = brak pliku) i dopisuje do binarki ładunek z obrazem (`Image::to_bytes`, format `SKIM` v1: pamięć po 3 bajty, teksty, błędy wykonania, opisy `STRUKTURA`, rozdziały, tablica wierszy, makra SAS, dane po `DANE`; bez listingu). Stopka: wersja 2, `SAKOEXE2`; flaga ładunku bit 4. Reszta ustawień (klucze, bęben, taśmy, czekanie, limit, POST MORTEM, `-d`) jak w `SAKOEXE1`. Uruchomienie nie parsuje ani nie analizuje programu; `Image::from_bytes` sprawdza zakresy. Testy: `sako-cli/tests/bundle.rs` (`compiled_bundle_*`), `bundle.rs` (znacznik ↔ rodzaj ładunku), `compile/tests.rs::image_bytes_roundtrip`.

## 14. Zdania logiczne jako rozkazy

`a [ w` bez usługi gospodarza: słowo krótkie w A, długie w AM; `◊` = `MNL`, `+` = `DOL`, negacja = `OSL` z maską 0xFFFFFF (dla długich osobno na A i M przez `ZAM`), obrót o stałą = `LCA`/`LCD`, obrót o zmienną: liczba do B, `PEB 23` (47), `PPB`, `LCA 0 +`/`PCA 0 +`; |n| poza zakresem wywołuje `Obrot`. Stałe są składane przy kompilacji funkcjami interpretera (`log_and_or`, `log_not`, `log_shift`). Wynik bit w bit jak w interpreterze (`k5_logika.sako`).

**Pomiar** (`--limit S:0`, release, kontener): `hash.sako` interpreter 0,15 s, `-k` 0,32 s; `rnd.sako` 0,021 s / 0,042 s; wydruki równe. Kompilat jest ok. 2× wolniejszy: koszt to wywołania podprogramów (ok. 330 rozkazów na `RND`, ~13 ns na rozkaz emulatora), nie logika. Możliwe zyski: pomijanie znaczników `*_OK` wyników przy statycznie pewnym przypisaniu (ok. 20% rozkazów), szybszy `Cpu::step`.

## 15. Odbiór: framework laravel

`make -s test SAKO="$PWD/sako-k"` i `make build` **nie przechodzą**: kompilator odmawia, bo jedyny rozdział `laravel.sako` nie mieści się w pamięci adresowalnej ZAM-41 (adres i B mają 15 bitów, 32768 słów; kontrola jest per rozdział, §3). `build.sako`: jeden rozdział, 243 330 słów (kod 167 482, stałe 483, miejsca robocze 456, zmienne 2 247, bloki 72 662 z czego program główny 4 457); `build-dev.sako` jeszcze więcej. Więc `./req.sh` nie ma czego mierzyć; interpreter: 19 passed. Komunikat odmowy wypisuje podział dla każdego rozdziału (jedna linia na rozdział).

Czego brakuje (lista):
1. Pole bloków (72–90 tys. słów statycznych bloków podprogramów) przekracza pamięć samo, bez kodu. Rozdziały się nakładają, więc podział programu na rozdziały (każdy z własnym kodem i blokami) to właściwy sposób; w jednym rozdziale limit zostaje.
2. Kod: ok. 10,7 tys. gałęzi rozdzielacza funkcji formalnych (`FN…`, każde wywołanie przez funkcję formalną powtarza podstawienie argumentów dla każdego kandydata, ~200 tys. słów) oraz ok. 20,7 tys. wywołań błędów `SSL RT7` (2 słowa każde, w tym nieosiągalne niezgodności rodzajów). Zmniejszenie wymaga wspólnego podstawienia przez B (`PZA 2+2k +` względem `E'`) z kontrolą rodzaju w czasie wykonania i współdzielenia stubów błędów; nawet wtedy 1. blokuje.
3. Diagnostyka: `sako -k --sas plik.sas` zapisuje listing także dla zbyt dużego obrazu, a komunikat odmowy podaje podział dla każdego rozdziału (kod/stałe/miejsca robocze/zmienne/bloki).
