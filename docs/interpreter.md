# Interpreter SAKO: szkic projektu

Dokument projektowy interpretera SAKO (główny dialekt: **ZAM-41**, **ZAM-2** jako drugi tryb). To nie implementacja: kod występuje tylko jako szkice typów i sygnatur. Wszystkie reguły języka pochodzą z rozdziałów `docs/sako/02…13` i `docs/zam-41/`, a tu są tylko linkowane. Oznaczenia: **[założenie]** to decyzja już podjęta (przyjęta przez autora projektu), **[propozycja]** to decyzja projektowa do zatwierdzenia, **[wniosek]** to wynika ze źródeł pośrednio. Pozostałe oznaczenia pewności jak w [README](sako/README.md).

Skróty linków: `02`=[leksyka](sako/02-leksyka-znaki-kody.md), `03`=[liczby](sako/03-liczby-i-arytmetyka.md), `04`=[wyrażenia](sako/04-wyrazenia.md), `05`=[zdania](sako/05-zdania.md), `06`=[deklaracje](sako/06-deklaracje-i-pamiec.md), `07`=[we/wy](sako/07-wejscie-wyjscie.md), `08`=[podprogramy](sako/08-podprogramy-i-rozdzialy.md), `09`=[bęben/taśmy](sako/09-beben-tasmy.md), `10`=[system](sako/10-system-translator.md), `11`=[gramatyka](sako/11-gramatyka.md), `12`=[dialekty](sako/12-dialekty.md), `13`=[SAS](sako/13-wstawki-sas.md), `ARCH`=[architektura ZAM-41](zam-41/architektura.md), `PO`=[pytania-otwarte](sako/pytania-otwarte.md).

---

## 0. Założenia (decyzje podjęte)

1. **[założenie] Język implementacji: Rust.** Jeden rdzeń (`no_std`-przyjazny tam, gdzie się da, bez zależności od systemu plików) kompilowany natywnie (CLI) i do **WASM** (przeglądarka, playground). Wejście/wyjście przez abstrakcje (§4.4), nie przez `std::fs`/`std::io` w rdzeniu.
2. **[założenie] Tryb „samodzielnego pliku wykonywalnego”** jak w QuickJS ([bellard.org/quickjs](https://bellard.org/quickjs/)): binarka interpretera z dołączonym tekstem programu. Warianty i wybór: §8.3.
3. **[założenie] Interpreter, nie kompilator** do kodu maszynowego. Później możliwe: kompilator SAKO→SAS, asembler i emulator ZAM-41 ([zam-41/](zam-41/)). Interpreter ma wtedy być **wzorcem (oracle) do testów różnicowych**, więc jego semantyka musi być bitowo wierna (§3), a nie „mniej więcej poprawna”.
4. **[założenie] Arytmetyka bit-wierna** względem ZAM-41: całkowite 24-bitowe znak-moduł z nadmiarem; ułamkowe 2 słowa (mantysa 38 bitów znak-moduł, cecha 8 bitów + znak, normalizacja, zero = `…4000.0377`) [03 §1–3]. **`f64` nie służy do obliczeń wynikowych.**
5. **[założenie] Formatowanie `DRUKUJ` dokładnie wg algorytmu z [07 §8.2–8.3](sako/07-wejscie-wyjscie.md)** (obcięcie/zaokrąglenie do 12 cyfr znaczących, potem połówka w górę do `a2` miejsc itd.).
6. **[założenie] Testy:** korpus [tests/from-books/](../tests/from-books/README.md): wydruki JL porównywane po normalizacji spacji, fragmenty G ściśle (znak po znaku, `␣`).
7. **[założenie] Brak kontroli zakresu indeksów jak w oryginale** [06 §10.1, G 70], ale z opcjonalnym trybem „bezpiecznym”.
8. **[założenie] Mińsk-22 poza zakresem**.

---

## 1. Cele i niecele

### 1.1. Cele

- **Wierność wartości i wydruków** dla programów poprawnych: ten sam tekst wydrukowany znak po znaku co ZAM-41 (z dokładnością do wiarygodności korpusu, [tests/from-books/README.md](../tests/from-books/README.md)).
- Pełny rdzeń języka ZAM-41: zdania z [05](sako/05-zdania.md), deklaracje [06](sako/06-deklaracje-i-pamiec.md), we/wy [07](sako/07-wejscie-wyjscie.md), podprogramy i rozdziały [08](sako/08-podprogramy-i-rozdzialy.md), bęben i taśmy [09](sako/09-beben-tasmy.md), funkcje standardowe [04 §5, Dodatek B].
- **Wierność modelu pamięci**: płaska tablica słów 24-bitowych, aliasowanie bloków całkowitych i ułamkowych (§3.4), bo część przykładów G na nim polega [06 §10.1].
- Diagnostyka w stylu oryginału: błędy wykonania `****…** KK` [10 §3, G 386–390], błędy translacji z numerami Dodatku G [G 377–382], opcjonalny POST MORTEM.
- Ten sam rdzeń w CLI, w WASM i jako plik wykonywalny z osadzonym programem.
- Konfigurowalne przełączniki dialektu i decyzje P1 (§6), tak by nowy dowód ze źródeł zmieniał jedną stałą, nie architekturę.

### 1.2. Niecele (na start)

- **Wstawki SAS [stan: wykonywane na emulowanym ZAM-41, etap 1 z §3.7].** Zdania `JEZYK SAS … JEZYK SAKO` [13] są parsowane i asemblowane przy starcie (`Interp::new`), a wykonanie zdania to uruchomienie procesora na pamięci wspólnej ze zmiennymi SAKO. Błędy składni to błędy translacji z numerem G. Makrorozkazy funkcji elementarnych `SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN` liczy gospodarz (etap 3, §3.7). Nie ma: pozostałych makrorozkazów i funkcji S (błędy translacji 48 i 54), `SDY` (nieobsługiwane). Interpreter nadal nie odtwarza SO poza obszarem wektorów błędów (§3.7).
- Brak emulacji maszyny poza wstawkami SAS (przerwania, kanały, czasy). Zdania SAKO nie mają kodu maszynowego; adresy danych są adresami maszynowymi płaskiej pamięci (bloki, `ADR`, §3.7).
- Brak odtworzenia SO-141/JOM poza tym, co sensowne dla programu (§5). Wieloprogramowość, `LIKWIDUJ STOP` interaktywne, czas procesora (`POZOSTALO CZASU`) pomijane lub udawane.
- Brak M22. ZAM-2 dopiero po ZAM-41 (§6, M7).
- Brak optymalizacji; wydajność ważna tylko na tyle, by korpus i pętle rzędu 10^7 iteracji szły w sekundach.

---

## 2. Architektura

Potok: **tekst → wiersze → leksemy → AST → analiza statyczna → program wykonywalny → maszyna wirtualna**.

```
źródło ──► Preprocess (wiersze, znaki KW6, przeniesienia ,-)
       ──► Lexer (sterowany zwrotami; konteksty surowe)
       ──► Parser (zdania; wyrażenia)
       ──► Analyzer (tablica symboli, etykiety, POWTORZ, podprogramy, rozdziały, przydział pamięci)
       ──► Program (kod pośredni dla rozdziału)
       ──► Machine (pamięć słów, bęben, taśmy, IO, diagnostyka)
```

### 2.1. Przygotowanie wiersza i leksyka [02]

- Wejście jako UTF-8; wewnętrznie klasyfikacja znaków wg tabeli KW6 (I/N/ND, [02 §1.1, §7]). Mapowanie glifów: `◊`, `×`, `*`/`*` (mnożenie vs potęga, [02 §1.4]), `]` i `>` (większe; pary równoważne), `[`/`≡`. `x` jako mnożenie wyłącznie opcją `mul_x` (zmienna `X` istnieje; JL pisze `2 x Z`) [02 §10 pkt 1]. **[propozycja]** domyślnie `mul_x = auto`: `x` między dwoma operandami, gdy `X` nie jest zadeklarowaną/użytą nazwą jednoliterową — dopiero po M1, w M1 wyłączone.
- **Wielkość liter:** składana do wielkich już w preprocesorze, poza kontekstami surowymi (`TEKST`, dane) [02 §10]; korpus JL jest małymi literami [tests/from-books/README.md].
- **Wiersz:** ucięcie na NL; liczenie znaków istotnych (limit 120, błąd translacji 1; spacje nie liczą się — decyzja PO 9.1); wiersze komentarza (`:` lub `K)` jako pierwsze znaki istotne); wiersz pusty pomijany; przeniesienie przy `,-` na końcu [02 §10 pkt 2–4]. Numer wiersza fizycznego zachowany do komunikatów.
- **Prefiks wiersza:** `{ '*' | alnum+ ')' }*` — etykiety (4 pierwsze znaki znaczące, [02 §10 pkt 6]) i gwiazdki `POWTORZ`. `K)` odróżnia się od etykiety tym, że etykieta zaczyna się cyfrą.
- **Konteksty surowe** (nie klasyfikować znaków): wiersz po `TEKST`, `n` wierszy po `TEKST WIERSZY n`, dane `TABLICA`/`TABLICA OKTALNA` do wiersza z `*`, wstawki `JEZYK SAS`, czołówki. Lekser jest więc **sterowany przez parser** (parser mówi „następny wiersz jest surowy”) albo działa wiersz po wierszu z maszyną stanów [02 §10 pkt 5; 11 §5]. **[propozycja]**: parser zdaniowy odbiera od preprocesora strumień *wierszy*, a nie tokenów; lekser tokenizuje jeden wiersz, a konsumpcję wierszy surowych wykonuje parser przez `lines.next_raw()`.
- **Zwroty ze spacjami:** spacje nieistotne wszędzie poza kontekstami surowymi; po usunięciu spacji dopasowuje się **najdłuższy zwrot** z tabeli [02 §6.2] (`SKOCZDO`, `GDYBYLNADMIAR`, `TABLICAOKTALNA`, `TEKSTWIERSZY`, `IDZDOROZDZIALU`); skracanie zwrotów niedozwolone [02 §11 pkt 8]. Warianty `LINIA/LINII`, `SPACJA/SPACJI`.
- **Nazwy:** po usunięciu spacji, znaczą 4 pierwsze znaki (zmienne, bloki, etykiety), 3 (funkcje definiowane, podprogramy, funkcje języka) [G 32; 04 §9.1]; brak słów zastrzeżonych — kolizje nazwa/zwrot rozstrzyga składnia (§2.2).
- **Liczby:** literały dziesiętne całkowite (≤ 8 388 607), ułamkowe (z `.`/`E`), oktalne (`77.77.00.1`, [03 §4]); konwersja literałów dziesiętnych → Float48 **dokładna** (arytmetyka całkowita dużej precyzji, §3.2) z zaokrągleniem sterowanym P1.1.

```rust
enum Tok { Num(NumLit), Name(NameBuf /*po spacjach, pełna*/), Op(char), LParen, RParen, Comma, Colon, Eq, ... }
struct Line { phys_no: u32, labels: Vec<Label>, stars: u8, body: String /*bez spacji*/, raw: String }
```

### 2.2. Parser [11 §5; 05; 04 §9]

- **Zdanie jako jednostka wierszowa.** Dla każdego wiersza: (1) po prefiksie wiersza spróbować dopasować **zwrot + pełną składnię zdania**; (2) jeśli się nie uda, **przypisanie** (`lewa = prawa`, `lewa [ logiczne`, formuła operacyjna `( … ) = F(…)`, przypisanie wielokrotne) [11 §5 „Kolizje nazwa↔zwrot”]. To rozwiązuje `GDYA = B : 1, INACZEJ 2` (zwrot) vs `STOP = 3`, `LINIA = 1` (przypisanie): decyduje to, co stoi po zwrocie (`=` zamiast `:`/etykiety).
- **Lookahead przypisania:** skan wiersza po zbilansowanym nawiasie lewej strony do `=`/`[` (LL(*), tani).
- **Wyrażenia arytmetyczne:** zejście rekurencyjne wg gramatyki z [04 §9.1] (ZAM-41, G): `wyr ::= [±] suma`, `suma ::= różnica {+ różnica}`, `różnica ::= iloraz {- iloraz}`, `iloraz ::= iloczyn {/ iloczyn}`, `iloczyn ::= potęga {◊ potęga}`, `potęga ::= pierwotne {* pierwotne}`. Przełączniki dialektu (§6): `unary_minus` (znak obejmuje całe wyrażenie vs wiąże pierwszy iloraz), `plus_minus_levels`, `mul_div_levels` (G: dwa poziomy; PO 2.2). Parser budowany z **tabeli priorytetów w konfiguracji**, nie na sztywno; test jednostkowy z drzewami dla `- 2 - 3`, `a+b-c`, `A◊B/C◊D` w obu trybach [04 §2.4, PO 2.1–2.2].
- **`NAZWA(...)`: indeks czy funkcja** — predykat semantyczny z tablicy symboli (deklaracje `BLOK`/`TABLICA`/`STRUKTURA` vs `PODPROGRAM`/funkcje języka) [04 §9.1]. Wymaga **dwóch przejść**: najpierw zebranie deklaracji rozdziału, potem parsowanie wyrażeń; **[propozycja]** parser zdań zostawia wyrażenia jako nieroztrzygnięte drzewo `Call|Index(name, args)` i rozstrzyga je analizator (§2.3).
- **Wyrażenia logiczne** (oktalne/bulowskie) [04 §9.3], **warunki** `GDY a > b`, `a = b` z typami mieszanymi, listy `DRUKUJ/CZYTAJ`, `POWTORZ OD … ` [05 §6].
- Błędy parsera → numery z Dodatku G tam, gdzie reguła jest jednoznaczna (§5.3); pozostałe jako „błąd składni (domyślny kod)”.

### 2.3. Analiza statyczna [05, 06, 08, 10]

Wykonywana **per rozdział** (jednostka kompilacji = program główny + podprogramy rozdziału, [08 §11 pkt 1]):

1. **Tablica symboli:** zmienne proste (przydział przy pierwszym wystąpieniu, [06 §10.1 pkt 3]), `CALKOWITE` (w kolejności tekstu, deklaracja przed użyciem), bloki/tablice/struktury, funkcje, podprogramy, nazwy z kolizjami (błędy 77, 78, 101…).
2. **Typowanie statyczne wyrażeń** (c/u) [04 §9.2]: stała z kropką/`E` = u; `/` zawsze u; `+ - ◊ *` c tylko przy dwóch c. Wynik: węzły AST opatrzone typem i **jawnymi konwersjami** (c→u bez straty; u→c zaokrąglenie + nadmiar) [03 §6].
3. **Etykiety:** słownik etykiet rozdziału (4 znaki), unikalność w obrębie rozdziału/podprogramu (PO 3.4), rozwiązanie `SKOCZ DO`, `GDY …: e1, INACZEJ e2`, `SKOCZ WEDLUG`, `STOP etykieta`. Skok do nieistniejącej etykiety → błąd translacji.
4. **`POWTORZ` i gwiazdki:** parowanie `*)` z `POWTORZ` **pozycyjne (stos)**, `OD e1` ignorowane (ZAM-41, [05 §13 pkt 3; G 92]). Pętla rozwijana do kodu pośredniego wg definicji przez `GDY` + `SKOCZ DO` [G 93, 96]: `i = j`, ciało, `GDY i = l`, `i = i + k` (całkowite) i wariant ułamkowy `ABS(k/2) > ABS(i-l)` [05 §13 pkt 1–2]. Położenie `*)` względem etykiety rozstrzyga, czy skok pod etykietę wykonuje inicjalizację (`*) 3)` nie; `3)*)` i `* 3)` tak) — implementować jako jawne „punkty wejścia” w kodzie pośrednim. Błędy 10, 26, 31, 75, 95 [05 §13].
5. **Podprogramy:** nagłówek `PODPROGRAM : (wyniki) = NAZ(formalne)`, ramka statyczna (§3.5), funkcje formalne, `n ( ) = a`, `WROC` [08].
6. **Rozdziały:** numeracja, `KONIEC [:] n` wybiera rozdział startowy, rozdział 0 = tekst przed pierwszym `ROZDZIAL` [08 §11 pkt 11]. `KONIEC ROZDZIALU` i skale ZAM-2 (`USTAW SKALE`) w ZAM-41 pomijane [G 326–327].
7. **Przydział pamięci** wg [06 §6] (kolejność: pierwszy zadeklarowany najwyżej, stos malejący, §3.4).

### 2.4. Reprezentacja programu: AST vs kod pośredni

| Opcja | Plusy | Minusy |
|---|---|---|
| **A. Drzewiasty interpreter po AST** | najprostszy; łatwa diagnostyka | `GDY`/`SKOCZ DO`/skok do etykiety wewnątrz pętli (`3)*)`) wymagają mechanizmu „skocz do zdania” w drzewie; wolniejszy |
| **B. Płaski kod pośredni (lista zdań z indeksami skoków) + AST wyrażeń** | SAKO jest językiem **zdań liniowych z etykietami**: naturalny `pc`; skoki, `SKOCZ WEDLUG`, `POWTORZ` (po rozwinięciu), podprogramy i rozdziały to ten sam mechanizm | dodatkowy etap „lowering” |
| C. Bytecode stosowy | szybkość, serializacja | koszt bez realnej potrzeby |

**[propozycja] B:** `Vec<Stmt>` na rozdział, wyrażenia jako drzewa (`Expr`) wykonywane rekurencyjnie, skoki jako indeksy. To też najlepsza podstawa pod późniejszy kompilator do SAS: jedna lista zdań ≈ jedna lista instrukcji do wygenerowania, a ten sam `Stmt` jest jednostką logowania śladu (porównywalnego z przyszłym emulatorem).

```rust
enum Stmt {
    Assign { lhs: LValue, rhs: Expr, ty: Ty },          // arytmetyczne
    AssignLogic { lhs: LValue, rhs: LExpr },
    AssignMulti { targets: Vec<MultiTarget>, rhs: Expr },
    Goto(StmtIdx), GotoIdx(Box<Expr>, Vec<StmtIdx>),    // SKOCZ WEDLUG
    If { rel: Rel, a: Expr, b: Expr, then_: Target, else_: Target },
    IfOverflow { then_: Target, else_: Target }, IfKey { n: u8, then_: Target, else_: Target },
    Print(Vec<PrintItem>), Read(Vec<ReadItem>), Text(String), Line(Expr), Space(Expr), /*…*/
    Call { sub: SubId, args: Vec<Arg>, results: Vec<Lhs> }, Return,
    EnterChapter(Expr), Stop(Label), End,
    Sas(RawLines),                                       // §1.2
}
```

**[stan implementacji]** Zdania to płaska lista `Stmt` z indeksami skoków (opcja B), a wyrażenie to lista RPN `Item` w AST (`ast.rs`, `Expr::id` nadawane po parsowaniu). `Interp::new` kompiluje każde wyrażenie każdej jednostki (`interp/code.rs`) do `Vec<Op>` z nazwami rozwiązanymi raz: stałe jako gotowe `Value`, zmienna prosta jako slot, element bloku jako `BlockId` + liczba indeksów, funkcje standardowe jako enum `StdFn`, funkcje definiowane jako cel (`FuncRef`), `SUM`/`ILN` z planem policzonym raz. Cele przypisań i zmiennych sterujących `POWTORZ` (`Tgt`) są rozwiązane tak samo. `eval` wykonuje tylko postać skompilowaną; nie ma osobnej ścieżki po `Item`.

### 2.5. Wykonanie

Zmienne proste jednostki to `Ctx::vars: Vec<Option<Value>>` (`None` = bez wartości), bloki to `Ctx::blocks: Vec<BlockDecl>`; tablica symboli `Syms` (`NameKey` → slot / `BlockId`, współdzielona przez `Rc`) służy wolnym ścieżkom (`get_var`/`set_var`, `CZYTAJ`, wywołania, SAS, POST MORTEM).

`Machine::step()` w pętli `pc`; stan: `pc`, pamięć słów (§3.4), wskaźnik nadmiaru (`overflow_flag`), wskaźniki zmiennoprzecinkowe, rejestr kluczy, stos wywołań (tylko adresy powrotu, bez ramek), bieżący rozdział, stan we/wy. Błędy wykonania „miękkie” (kontynuuj z wartością zastępczą z tabeli kodów, [10 §3.2]) i „twarde” (przyczyna zakończenia) jako dwa warianty `Result<_, RtError>` / `Continue(value)` [04 §9.2]. Limit kroków i przerwanie z zewnątrz (WASM nie może blokować na zawsze) — `run(max_steps) -> Yield | Done` [§4.4].

---

## 3. Model danych i pamięci

### 3.1. Int24 [03 §1–2, G 27; KO 61]

Całkowita: znak-moduł, 24 bity (bit 23 = znak, 23 bity modułu), zakres ±8 388 607, **dwa zera** (`00000000`, `40000000` oktalnie) [03 §2]. Typ `Int24(u32)` przechowuje surowy wzorzec 24 bitów (nie `i32`), żeby `-0` dało się odróżnić i aliasować w pamięci.

```rust
#[derive(Copy, Clone, Eq, PartialEq)] struct Int24(u32);     // 24 bity
impl Int24 { fn from_i32(v:i32)->(Int24,Ovf); fn to_i32(self)->i32; fn neg(self)->Self; fn is_zero(self)->bool;
             fn add(self,o:Self)->(Self,Ovf); fn sub(..); fn mul(..); fn divr(..)->Flt48 /* / zawsze ułamkowe */; fn div_int(..); fn modulo(..) }
```

- **Nadmiar**: wynik poza ±(2^23−1) ustawia lepki wskaźnik; `GDY BYL NADMIAR` odczytuje i zeruje [05 §7; G 103]. Wartość po nadmiarze — **[wniosek]** zawinięcie modulo 2^24 w reprezentacji znak-moduł (moduł mod 2^23, zachowany znak — dokładny wariant P1.2, §6) z flagą `Overflow`. Przełącznik `int_overflow_value = wrap_mod23 | wrap_twos | saturate`.
- `MOD`/`DIV` przez 0: nadmiar i wynik 0 [03 §12 pkt 9]. Potęga całkowita: powtarzane mnożenie z flagą [04 §9.2].
- Operacje bitowe (oktalne, wyrażenia logiczne, przesunięcia `*`) na 24 bitach [04 §5; 03 §4].

### 3.2. Float48 [03 §3, G 28–29, 31; KO 63]

Dwa słowa 24-bitowe: słowo 1 = znak mantysy (bit 23) + 23 starsze bity mantysy; słowo 2 = `[znak cechy:1][15 młodszych bitów mantysy][cecha:8]`. Mantysa 38 bitów (znak-moduł), cecha `|c| ≤ 255` ze znakiem; wartość `±m·2^c`. **Zero = słowo 1 zerowe, słowo 2 = `4000.0377`** (oktalnie: cecha −255 z bitem znaku cechy). Liczba znormalizowana: najstarszy bit mantysy = 1 (dokładne ustalenie bitu „twardego”: [03 §3], rys. 4 G 31; wątpliwość znaku w PO 1.8).

```rust
#[derive(Copy, Clone)] struct Flt48 { w1: u32, w2: u32 }      // pamięciowy układ bit-w-bit
struct Unpacked { neg: bool, mant: u64 /*38 bitów, znormalizowana*/, exp: i16 /*-255..255*/ }
impl Flt48 { fn unpack(self)->Result<Unpacked,NotNormalized>; fn pack(u:Unpacked)->Self; const ZERO: Self;
             fn add(self,o:Self,m:&Mode)->(Self,FFlags); fn mul(..); fn div(..); fn from_int(Int24)->Self; fn to_int(self,m:&Mode)->(Int24,Ovf); fn cmp(..) }
```

- **Wszystkie działania na liczbach całkowitych** (`u64`/`u128`): iloczyn mantys 38×38 → 76 bitów w `u128`, iloraz przez dzielenie `u128`, dodawanie z wyrównaniem (guard/sticky), normalizacja, zaokrąglenie wg `mant_round = nearest_half_up | nearest_even | truncate` (P1.1). **[propozycja]** domyślnie: zaokrąglenie do najbliższej, połówka od zera (hipoteza PO 1.1), a w trybie „sprzętowym” (`hw_kw`) wg KO `pao_z` po przepisaniu [zam-41/rozkazy.md DOZ/MNZ], jeśli się uda odtworzyć.
- **Nadmiar/niedomiar**: cecha > 255 → nadmiar: z `NIWELUJ NADMIARY : TAK` wynik = ±(1−2^−38)·2^255, bez niwelowania komunikat `ZN/ZP`; cecha < −255 → niedomiar: zero z `NIWELUJ: TAK`, inaczej komunikat (PO 1.6) [03 §7; 10 §2]. Dzielenie przez 0 → `ZZ` (PO 1.5).
- **Zero**: jedno kanoniczne `+0` po każdej operacji; porównania `GDY` traktują ±0 jako równe, dla `>` fałsz [05 §13 pkt 5; PO 1.7]. Nie-znormalizowane słowa w pamięci (np. niezainicjowane, aliasy bloków) → przy `unpack` błąd „AL/PC/AX” zależnie od funkcji (PO 5.1), tryb domyślny: traktuj wzorzec dosłownie, zgłoś ostrzeżenie.
- **Konwersje:** c→u dokładnie; u→c: zaokrąglenie do całości (połówka — P1.3, domyślnie od zera), potem kontrola 23 bitów z flagą nadmiaru [03 §6.3; 12 §5 `round_frac_to_int`]. `ENT` — obcięcie ku zeru (P1.4) [03 §6.4].
- **Literały dziesiętne:** dokładne przeliczenie (`10^k` jako liczby dużej precyzji; małe `BigUint` na `u128` lub tablicy `u64`) i zaokrąglenie do 38 bitów. Test 0,1 (PO 1.1) i tabela G 29.
- **Dwuprecyzja** (`DOD`, `ODD`, `MND`, `DZD`, `IKD`, `IDK`, `ABD`, `CZD`, `DRD`, [03 §8]): M8, zrobione (`num/dbl.rs`, `interp/dbl.rs`; PO 1.12).

### 3.3. Funkcje elementarne (`SIN`, `COS`, `EXP`, `LN`, `PWK`, `ARC`, …) — problem

Oryginalna biblioteka SAKO (Część III „Biblioteka”, nieznana, PO „Czego szukać” pkt 1) zwracała wartości z jakimś **błędem własnym** funkcji, nie „poprawnie zaokrągloną” wartością. Odtworzenie bitów wymagałoby jej algorytmów. Dlatego:

- **[propozycja] Tryb domyślny `funcs = correct`:** wynik **poprawnie zaokrąglony do 38 bitów mantysy** (z funkcji obliczonej z zapasem precyzji), nie algorytm biblioteki ZAM-41. Rozbieżności z wydrukami w ostatniej cyfrze są wtedy możliwe — liczone jako różnica ≤ 1 ulp w testach JL (patrz §7.3).
- **Zakaz użycia `f64::sin` itp. jako wyniku**: `f64` ma 53 bity, więc wynik po zaokrągleniu do 38 bitów obciążony jest ryzykiem **podwójnego zaokrąglenia** (przypadek, gdy dokładna wartość leży blisko połowy między dwiema liczbami 38-bitowymi, a `f64` ją przesunął). Dla 53−38 = 15 bitów zapasu błąd jest rzadki (~2^−15 przypadków), ale niezerowy i niereprodukowalny między platformami (libm przeglądarki vs natywna).
- **Rozwiązanie:** własne obliczenia w arytmetyce stałoprzecinkowej `u128`/„double-double” z ≥ 64 bitami zapasu (szeregi Taylora/CORDIC z redukcją argumentu, stałe π, ln 2 z bitową precyzją), a następnie jedno zaokrąglenie do 38 bitów. `f64` wolno użyć **pomocniczo**: jako przybliżenie startowe i w testach (oracle z tolerancją), nigdy jako wynik przy `funcs = correct`.
- Tryb opcjonalny `funcs = klib` (po znalezieniu biblioteki, M9+): dokładny algorytm oryginału — interfejs `trait Elementary { fn sin(&self, x:Flt48)->(Flt48,Err) … }` pozwala podmienić.
- Błędy dziedziny (`AL`, `AX`, `LN`, `EX`, `AP`, `AS` [10 §3.2; 04 §9.2]) są zgłaszane wg tabeli kodów, niezależnie od trybu.

### 3.4. Bloki, struktury, pamięć [06]

- **Pamięć = `Vec<u32>` słów 24-bitowych** (adres = indeks słowa) [06 §10.1 pkt 1]. Całkowita = 1 słowo, ułamkowa = 2 kolejne. Zmienne proste i bloki są przydzielone w jednej płaskiej tablicy, co zapewnia aliasy: `K(4)` niszczące `J(0)`, `L(2,2) ≡ K(2)`, `K(7)` ↔ `I(2)` + połowa `N(0)` [G 70; 06 §10.1].
- **Rozmiar bloku:** `BLOK (n1,…,nm)` ma `∏(ni+1)` elementów (**n+1**, od 0) [06 §10.2]. **Kolejność w wierszach (row-major):** `poz = (…((I1·d2 + I2)·d3 + I3)…)·dm + Im`, `adres = baza + poz·(1|2)`. `STRUKTURA` zmienia tylko wymiary `d_j` dla pary (zdanie, nazwa); kontekst wymiarów przypisany do odcinków tekstu (ostatnie wykonanie zdania `STRUKTURA`) [06 §5, §10.2].
- **Kolejność przydziału (zgodność aliasów):** stos **malejący**: pierwszy zadeklarowany blok najwyżej, kolejne niżej [06 §6.3; 08 §11 pkt 10; PO 5.4 — niepewne]. Zmienne proste przy pierwszym wystąpieniu, wewnątrz tej samej płaskiej przestrzeni. Dokładne adresy absolutne (luki 7032/7028, POST MORTEM) są P3 — adresy bazowe konfigurowalne (`mem_base`, `mem_top`), domyślnie wartości z przykładów G 288/JL [wniosek].
- **Brak kontroli indeksów** domyślnie; tryb `safe` (opcja): dla każdego dostępu do elementu `poz ∈ [0, ∏d_j)` dla zadeklarowanych wymiarów, inaczej błąd wykonania „INDEKS POZA BLOKIEM” (własny kod, bez numeru z Dodatku H); w trybie `safe` aliasowanie poza blok daje błąd, więc część przykładów G (T-aliasy) **musi** iść w trybie `compat` [06 §10.2; PO 5.3]. Statyczne stałe indeksy poza zakresem → błąd translacji (24/27/30) zawsze.
- **Niezainicjowana pamięć:** domyślnie zera (P1.5.1); opcja `uninit = zero | pattern | warn` (wzorzec `…` i ostrzeżenie przy odczycie niezapisanego słowa — przez bitmapę „dotknięć”).
- **`TABLICA`/`TABLICA OKTALNA`:** dane inicjowane **przy każdym wejściu do rozdziału** [G 215; 06 §10.3].
- **`ADR`**: zwraca adres słowa w płaskiej przestrzeni — dosłownie zgodny z `mem_base`.

### 3.5. Podprogramy: ramki statyczne [08 §11]

- Każdy podprogram ma **jedną statyczną ramkę** (parametry formalne + lokalne zmienne) w przestrzeni pamięci; adres powrotu na osobnym stosie `Vec<RetAddr>` (bez zagnieżdżania ramek) [08 §11 pkt 3].
- **Brak rekurencji**: wykrycie wywołania, gdy ramka jest „aktywna” → błąd wykonania „REKURENCJA NIEDOZWOLONA” (PO 6.1; opcja `recursion = error | allow-stack`, w trybie `allow-stack` ramki są kopiowane — odstępstwo, nie wzorzec).
- Parametry formalne **trwają** (nie są czyszczone po `WROC`; `PODSTAW` aktualizuje tylko niepuste) [08 §11 pkt 4]. Kolejność wywołania: argumenty lewo→prawo, wpis do formalnych, bloki przez nazwę (referencja = adres początku pola), zmienne wynikowe proste kopiowane po `WROC` [08 §11 pkt 5–6].
- Funkcje formalne: wskaźnik `SubId` + zapamiętane parametry [08 §11 pkt 7]. Typy parametrów nie są sprawdzane w trybie `compat` (efekt bitowy); w `strict` — błąd [08 §11 pkt 8; PO 6.2].
- Wartość funkcji w „rejestrze wyniku” `n ( ) = a`; typ wartości = typ wyrażenia [08 §5].

### 3.6. Rozdziały i bęben [08 §6; 09]

- **Rozdział** = osobna jednostka kodu + dane inicjalne (`TABLICA`), współdzielone pamięć bloków. `IDZ DO ROZDZIALU e` ładuje kod rozdziału; **nie zeruje** i **nie dotyka** pamięci danych, w której leżą bloki (przydział tym samym algorytmem od tego samego adresu, [G 216; 08 §11 pkt 10]). Po powrocie do wcześniej wykonywanego rozdziału: regeneracja `TABLICA` i brak wartości formalnych (G 215). Tablica `Vec<Chapter>`, `chapter_no ≤ 32000`.
- **Bęben:** `Vec<u32>` słów krótkich, indeksowany od 0; ułamkowa = 2 słowa, blok = rozmiar w słowach [09 hints pkt 1]. Pojemność parametr (domyślnie 40 000, wg `BEB = 42384` w JL) [09 hints pkt 3]. Adres poza pojemnością → błąd własny (oryginał milczy). Trwa między rozdziałami; w obrębie jednego uruchomienia w pamięci, opcjonalnie plik (`-b N:plik`, blokowany na czas działania, §4.5) [09 hints pkt 4]. Rdzeń zna tylko liczbę słów obszaru danych; opcja `-b R:M` (§4.5) przelicza pojemność fizyczną na ten obszar w CLI.

### 3.7. Wstawki SAS: asembler i emulator ZAM-41 [13; ARCH; rozkazy]

**Stan: etapy 1–3 zrobione** (poniżej rzeczywiste API); wybrane `SDY` do decyzji.

Wstawka to kod maszynowy, który współdzieli pamięć ze zmiennymi SAKO [13 §1.4, §8 pkt 1c]. Interpreter wykonuje ją na emulowanym procesorze ZAM-41, a pamięcią maszyny jest płaska tablica `Interp::mem` (adres = indeks słowa, rejestr D = 0, F = 0).

**Moduły** (wszystkie w rdzeniu, bez zależności zewnętrznych):

- `zam41/opcodes.rs`: tabela 93 skrótów z G Dodatek E z wartościami słów (wspólna dla asemblera i emulatora). `PMM` = 49 wg KO (G drukuje 50, jak `UMM`).
- `zam41/cpu.rs`: rejestry A, M, B, LR, N i jeden krok rozkazu wg [rozkazy §2–§5], adres efektywny wg [ARCH §4]. Nie zna interpretera: zatrzymuje się z powodem (`STO`, rozkaz nielegalny, `SDY`, adres poza pamięcią), a decyzję podejmuje gospodarz.
- `sas/`: parser i asembler wstawki [13 §2]. Najpierw składnia i długość (do przydziału pamięci), potem słowa dla znanego adresu początku i adresów zmiennych. Błędy mają numery translatora z G (12–16, 47, 48, 50, 54).
- `interp/sas.rs`: `sas::plan` (przed przydziałem bloków: parsowanie, zbieranie list kumulowanych, długości kodu, miejsca zmiennych prostych, `shift`), `sas::assemble` (po przydziale: słowa z adresami bloków), `Interp::init_so_area`, `Interp::exec_sas` (wejście, pętla `sas_loop`, wyjście). Pola `Interp::cpu: Cpu` i `sas_inserts` (indeks zdania → `PlacedInsert`). Stałe polityki `SAS_FLOAT_TRAPS_SAKO`, `SAS_SHARES_OVERFLOW`, `SAS_LIST_CUMULATIVE`, `SYS_WORDS` (§6.2). Zatrzymania: `Termination::Sto(x)` dla `STO x ≤ 399`, `RunError::cause` dla `STO x ≥ 400` (x) i rozkazu nielegalnego (512); dostęp poza pamięć = 511.

**Układ pamięci maszyny** [wniosek z JL 32, 75; rozkazy §7.1]:

| Adresy | Zawartość |
|---|---|
| 0–855 | obszar SO. Słowa 0, 1, 2 zapisują `SDY`, `SLR`, `SUB`. Słowa 4 i 5 to wektory błędów zmiennoprzecinkowych: skok do pułapki gospodarza, który zgłasza błąd SAKO `ZN`/`ZP`/`ZZ` jak w zwykłym wyrażeniu (PO 10.5, polityka `SAS_FLOAT_TRAPS_SAKO`; `false` = `STO 504`/`STO 505` jak w gołym SO). Słowa 6–11 = `STO 506`, 16–30 = `STO 511`, 31 = skok do pułapki symbolicznego we/wy (nieobsługiwane), 35 nie ma szczególnego znaczenia (jak 34 i 36). Wykonanie rozkazu spod adresu 0–3, 12–15, 32 (poza pułapką błędu FP, osiągalną tylko przez wektor 4/5), 33 i 34–855 = wejście do SO, błąd wykonania (adres w komunikacie). Powrót z podprogramu to nie adres w SO, tylko adres `SAS_RETURN` (niżej). Zapisy do obszaru SO (także do wektorów 6–31, cudzego kodu, ramek i miejsc zmiennych) nie są chronione i trwają dla dalszych wstawek (znane uproszczenie, blokady D/G: PO 11.3). |
| od 856 | pola kodu wstawek (każda wstawka swoje, w kolejności tekstu), potem miejsca zmiennych prostych (klucz: rozdział, jednostka, nazwa; 1 albo 2 słowa), potem ramki podprogramów z wstawkami (po `2 + 2(n+k)` słów) i adresy zastępcze funkcji (po 2 słowa na podprogram rozdziału i na funkcję języka; tylko gdy są ramki) |
| dalej | bloki i tablice jak w §3.4; wierzchołek pola przesunięty o `shift` = 856 + kody + zmienne (limit `MAX_POOL_WORDS` liczony bez przesunięcia). `ADR` zwraca adres maszynowy; także program bez wstawek ma pole bloków za obszarem SO. Rozkaz adresuje 15 bitów, więc kody i zmienne wstawek muszą się zmieścić w 32768 słowach (inaczej błąd translacji 21), a bloki spoza tego zakresu są dla wstawki niedostępne (błąd translacji 13 przy asemblacji). |

Obraz wstawki (kod, stałe, `REZE` wyzerowane) jest dopisany do `tables` rozdziału i ładowany przy każdym wejściu do niego, także pierwszym, tak jak `TABLICA` [G 215]; obszar SO jest zapełniany raz (`init_so_area`, ponownie po `reset_for_rerun`): kod może się sam modyfikować i trzymać dane w `REZE` między wykonaniami w obrębie rozdziału.

**Wykonanie zdania wstawki:**

1. Zmienne proste z listy (w bieżącej jednostce) są kopiowane do swoich miejsc: całkowita jedno słowo, ułamkowa dwa [06 §6.1]. Bloki nie są kopiowane, bo leżą w `mem`. Wskaźnik nadmiaru SAKO trafia do N (PO 10.6, polityka `SAS_SHARES_OVERFLOW`).
2. LR := pierwsze słowo wstawki; kroki procesora liczą się do limitu kroków programu.
3. Wstawka kończy się, gdy LR = pierwsze słowo za nią (wykonanie „w kolejności”, PO 10.1). Wtedy zmienne wracają z pamięci, N wraca do wskaźnika nadmiaru i program idzie do następnego zdania SAKO. Skok poza pole bieżącej wstawki (z wyjątkiem słów 0–31) jest błędem wykonania (PO 10.7).
4. `STO x` (x ≤ 399) kończy program z przyczyną x; x ≥ 400 to błąd wykonania z przyczyną x [rozkazy §7.2]. Rozkaz nielegalny (`PLA`, `OWW`, `PDG`, za długi łańcuch adresowania pośredniego) daje przyczynę 512. `SDY` jest na razie nieobsługiwane (błąd z wartością parametru).

Rejestry A, M, B trwają między wstawkami; zdania SAKO ich nie zmieniają [uproszczenie: kodu zdań SAKO nie emulujemy]. `CKA` czyta rejestr kluczy interpretera (klucz n na bicie n słowa, licząc od lewej) [wniosek].

**Nazwy z listy** działają kumulatywnie we wszystkich dalszych wstawkach tekstu programu (PO 10.2, polityka `SAS_LIST_CUMULATIVE`). Nazwa z listy oznacza w bieżącej jednostce: blok (adres elementu zerowego), zmienną formalną podprogramu (miejsce w ramce, etap 2) albo zmienną prostą (typ z `CALKOWITE`). Nazwa formalna podprogramu na liście ma adres pierwszego słowa swojej pary w ramce (etap 2, poniżej). Pozostałe identyfikatory to etykiety, lokalne dla wstawki (4 znaki znaczące). Etykieta na końcu wstawki wskazuje pierwsze słowo za nią, więc `SKO KONI` wychodzi z wstawki (PO 10.7).

**Etapy:**

1. **[zrobiony]** Wstawki w programie głównym, rozdziałach i podprogramach bez nazw formalnych na liście; pełna lista rozkazów legalnych; liczby, oktalne, teksty, `REZE`, etykiety, `*`, modyfikacja B i adresowanie pośrednie.
2. **[zrobiony]** Ramka podprogramu [13 §5], jedna statyczna na podprogram z wstawkami (`interp/sas.rs`: `plan`, `build_frame`, `sas_return`):

   | Słowo | Zawartość |
   |---|---|
   | `F'` (baza) | ULR adresu powrotu: bit 2 = 1, bit 5 = 0, bity 9–23 = `SAS_RETURN − 1` (`SAS_RETURN` = 32767), więc `WRO F'` daje LR = `SAS_RETURN` |
   | baza+1 | `SKO` na pierwsze słowo za parametrami (`SKO * + 1+2(n+k)`) |
   | dalej | po 2 słowa na parametr: argumenty w kolejności nagłówka, potem wyniki; nazwa formalna = adres pierwszego słowa pary |

   Ramka jest budowana przy każdym wejściu do wstawki z bieżących podstawień: argument prosty (całkowity: wartość i `+0`; ułamkowy: dwa słowa), blok przez nazwę (`(1<<22) | adres elementu 0`, `+0`; adres ≥ 2^15 to błąd), funkcja formalna (`SKO E' +`, `SKO E" +` z adresami zastępczymi), wynik prosty (bieżąca wartość albo zero). Adresy zastępcze: dwa słowa na każdy podprogram rozdziału i funkcję języka, wykonanie rozkazu spod nich daje błąd „wywołanie funkcji SAKO z wstawki nieobsługiwane”. Wyjście zwykłe (LR = koniec wstawki) przepisuje miejsca prostych argumentów i wyników do zmiennych formalnych (zmienną nieustawioną wcześniej tylko wtedy, gdy wstawka zmieniła jej słowa). Powrót (LR = adres z `F'` zapamiętany przy budowie ramki, czyli `SAS_RETURN`; inny cel, także po nadpisaniu `F'`, nie jest powrotem): to samo przepisanie, potem dla podprogramu bez listy wyników (funkcji) wartość z A (całkowita, typ z `CALKOWITE : nazwa`) albo A,M (ułamkowa), potem powrót jak `WROC` (`Flow::Return`). Program główny nie ma adresu powrotu: skok pod `SAS_RETURN` jest tam skokiem poza wstawkę. `SAS_RETURN` leży poza obszarem SO, polami wstawek i adresami zastępczymi (plan odrzuca program, w którym ramki ten adres zajmują: błąd translacji 21); wstawka bez ramek może sięgać do słowa 32767. Reguła wyjścia z wstawki (PO 10.7): sterowanie opuszcza pole tylko na koniec albo pod adres powrotu; inne cele poza polem to błędy z `sas_loop`. Odbiór: przykład `SIN` z G 356 (test `sin_address_example_from_g356`: wydruk = adres zastępczy `SIN` & 7777; G nie podaje wydruku).
3. **[zrobiony]** Makrorozkazy funkcji elementarnych [13 §2.10, §4; PO 10.9]: `SCT (ARG,WYNIK,K)` (K: 0 sin, 4 cos, 10 tg, 16 ctg), `ARS (ARG,WYNIK,Q)`, `ART (ARG,WYNIK)`, `EXP (ARG,WYNIK,K)` (0: e^x, 4: 2^x), `LNX (ARG,Q,WYNIK)`, `PKS (ARG,WYNIK,Q,K)` (0: √, 4: ∛), `PWN (ARG,WYNIK,N,Q)`. Rozwinięcie [wniosek]: asembler (`sas/macros.rs`, `Macro`) zamienia makro na 1 słowo znacznika (`OWW` z numerem makra 1–7 w parametrze) i po jednym słowie na parametr (kod 0, bity B/P, 15-bitowy adres); długość `1 + n` różni się od oryginału (nieznanego), więc `* + n` obok makra liczy się wg tej długości [SAS41 14]. Wykonanie: emulator zatrzymuje znacznik jako `Stop::Illegal`; `Interp::sas_macros` (adres → makro, z asemblacji) i porównanie słowa ze znacznikiem rozpoznają makro (kod samomodyfikujący, który zmienił słowo, daje zwykły błąd 512), a `exec_macro` (`interp/sas_macros.rs`) liczy parametry i ustawia LR := adres + 1 + n. Parametr to adres efektywny (`Cpu::effective_address`, ta sama logika co rozkaz, więc „adres lub adres adresu”, `A+`, `A*`) liczony w czasie wykonania. `ARG`, `WYNIK` to `Flt48` (2 słowa); `K`, `N` to adres słowa z liczbą całkowitą [G 357]; nieznane K albo N < 1 to błąd wykonania. `Q` to adres skoku przy błędzie dziedziny (`LN`, `AC`, `TG`, `AR`): LR := Q, `WYNIK` bez zmian. Makra bez `Q` (`SCT`, `ART`, `EXP`) i nadmiar/niedomiar zachowują się jak te same funkcje SAKO (`elem_result`: kody H, `NIWELUJ NADMIARY`). Wartości: `num::elem` (`sin`, `cos`, `tg`, `asn`, `atg`, `exp`, `ln`); nowe w `elem.rs` tylko tam, gdzie SAKO nie ma odpowiednika: `ctg` (`COS/SIN`), `exp2` (`exp(x·ln 2)`), `root(x, n)` (n = 2 i 3 dokładnie jak `PWK`, `PWS`; n ≥ 4 przez `exp(ln|x|/n)` w arytmetyce `Ext`, jedno zaokrąglenie). `PKS`/`PWN` parzystego stopnia z ujemnej to błąd dziedziny (skok pod `Q`), inaczej niż `PWK`. Liczba argumentów: za mało 50, za dużo 47 [wniosek]; `*` w argumencie 47 [G 354]; inne makra nadal 48.
Poza zakresem (błąd translacji z numerem G): pozostałe makrorozkazy, także rodzina `CZYTAJ`/`PISZ`/`DRUKUJ` (48: biblioteki M-SAS nie ma w korpusie), funkcje S `.xxx` (54).
- **Taśmy magnetyczne** [09 hints pkt 5–10; zrobione, M6]: stacje 0–7 to `Tape { blocks: Vec<TapeBlock>, head, chr, capacity_words }` w `interp/tape.rs` (bloki logiczne `Mep{nazwa[4], sekcja, ważność}`, `Data(≤1024 słów)`, `Mek`, `Mks`, `Mkz`; numer bloku TM = indeks). API: `Interp::set_tape/set_reels/tape/reels/current_reel`, `Interp::set_reel_store/release_reels` i trait `ReelStore` (magazyn szpul dla `ZMIEN`; domyślnie `MemoryReelStore`), `Tape::to_bytes/from_bytes`. Rdzeń nie robi I/O; pliki bębna i szpul z blokadami obsługuje CLI (§4.5).

---

## 4. Wejście i wyjście

### 4.1. Kodowanie znaków [02 §7; 07 §8]

- Wewnętrznie **KW6** (kody 0–63, A=21, `0`=48, SP=1, NL=58) wszędzie tam, gdzie program widzi kody: bloki `CALKOWITE` z znakami, `CZYTAJ WIERSZ`, `DRUKUJ WIERSZ` [07 §8.4; 02 §10 pkt 9]. Tablica `KW6 <-> char` w module `kw6.rs` (wiersze 12 i 61 niepewne, PO 9.4 — oznaczone `?`).
- Na zewnątrz **UTF-8**: strumień wyjściowy tłumaczony KW6→Unicode (`◊` → `◊` lub `*`/`x` wg opcji `out_glyphs`); znaki spoza KW6 w `TEKST` i komentarzach przechodzą bez klasyfikacji [02 §10; PO 4.7]. NL = `\n` (opcja `eol=crlf`); `LINIA 0` = `\r` [07 §8.1].
- Wejście: UTF-8 → KW6 z błędem dla znaków niemapowalnych w kontekstach klasyfikowanych (tekst surowy zachowuje bajty).

### 4.2. Zdania we/wy [07]

- **`DRUKUJ`**: lista rozwijana do ciągu zdań z jednym elementem, parametry `a1…a3` obliczane przed każdym wydrukiem [07 §8.4]. Formatowanie **dokładnie wg algorytmu §8.2** (`fmt_int`, `fmt_real`, sufiks wykładniczy 4 znaki, spacje przed znakiem, `a1 = 0`, `a3`, przepełnienie → `E+k`). Konwersja Flt48 → `x` w formacie dziesiętnym: liczba całkowita dokładna (`mant·2^c` jako `BigUint`/`u128`), zaokrąglenie **do 12 cyfr znaczących połówka w górę**, potem do `a2` miejsc — **arytmetyka dziesiętna dokładna, nie `f64`** (patrz 07 §8.3: naiwne `round()` na `double` łamie `-3.15 → -3.2`, `9.995 → 10.00`). Wariant (b) „konwersja binarno-dziesiętna maszyny” zarezerwowany dla emulatora [07 §8.3].
- `DRUKUJ OKTALNIE` (8 cyfr całkowita, 16 ułamkowa, `dd.dd.dd.dd`), `DRUKUJ WIERSZ`, `TEKST` (następny wiersz źródła, przycięcie znaków nieistotnych), `TEKST WIERSZY n`, `LINIA n`, `SPACJA n`, `STRONA` [07 §8.4].
- **`CZYTAJ`**: tokenizer danych w dwóch trybach — zmienna prosta (pierwsza liczba, reszta wiersza pomijana), blok (do wiersza `*`, sprawdzenie liczby danych); komentarz od litery do `=`, `:` lub NL; koniec danych → przyczyna zakończenia 62 (PO 4.7) [07 §8.4; PO 4.5].
- **`SEL`/`DOL`/`ODL`** (zmiana urządzenia): jedno wyjście (PO 4.8) z oznaczeniem urządzenia opcją `--out N=plik`.

### 4.3. Źródło programu a dane

Program i dane na jednym wejściu (jak taśma ZAM-41: czołówka, program, dane po `DANE`/pustych wierszach, [testy w tests/from-books/programy/](../tests/from-books/programy/)) albo osobno: `sako -d dane.txt prog.sako` (dane z osobnego pliku, §4.5). W trybie jednoplikowym separator: wiersz zaczynający się od `DANE` (jak JL).

**Wejście programu (decyzje interpretera, nie reguły G):** wiodący BOM UTF-8 jest usuwany w `Source::new`; tabulator traktujemy jak spację (znak nieistotny) poza wierszami surowymi (`TEKST`, dane), bo pliki z edytorów windowsowych go zawierają, a KW6 go nie zna. `TRANSLACJA` kończy czołówkę tylko przed pierwszym zdaniem programu (wiersze wyglądające na program, np. `TEKST`, `CZYTAJ`, przypisanie, albo `DANE`, przerywają szukanie), więc słowo w tekście lub w danych niczego nie zjada. `STOP` bez etykiety jest błędem składni (stała `STOP_WITHOUT_LABEL_ALLOWED`, PO 3.5); stała całkowita poza ±8388607 to błąd translacji 4; za mało wierszy dla `TEKST WIERSZY n` to błąd 7; `BC` w `CZYTAJ` to błąd miękki (wartość 0).

### 4.4. Strumienie w CLI i w WASM

Rdzeń widzi tylko traity (bez `std::io`):

```rust
trait Output { fn put(&mut self, bytes: &[u8]); fn flush(&mut self) {} }       // KW6→UTF-8 robi warstwa wyżej
trait Input  { fn next_line(&mut self) -> Option<String>; }                     // None = koniec danych
trait Host   { fn out(&mut self, dev: u8) -> &mut dyn Output; fn inp(&mut self, dev: u8) -> &mut dyn Input;
               fn tape(&mut self, n: u8) -> Option<&mut dyn Tape>; fn now_ms(&self)->u64; fn key_register(&self)->u32; }
```

| | CLI | WASM |
|---|---|---|
| Wyjście | `stdout` (lub `--out plik`), buforowane | bufor w pamięci WASM, przekazywany do JS co N kroków/na `flush` |
| Wejście | `stdin`/plik danych | bufor przekazany z JS; `next_line` zwraca `None` = brak danych (błąd 62, bez blokowania) |
| Pętla | blokująca | `run(max_steps)` zwraca `Yield`; JS wznawia (nie zawiesza karty), opcja `Worker` |
| Czas/klucze | `Instant`, `klucze=` w pliku konfiguracji (§4.5) | JS |
| Taśmy/bęben | pliki | pamięć + eksport/import blobów |

WASM: `wasm-bindgen`, API `new Interp(source, opts)`, `step(n)`, `take_output()`, `feed_input(str)`, `snapshot()` (pamięć dla widoku zmiennych). **[propozycja]** brak wątków; brak `std::time` w rdzeniu.

---

### 4.5. Wiersz poleceń

```
sako [opcje] kod.sako
sako --pomoc [TEMAT]
sako -b 2k:beben.bin -d arkusz.txt kod.sako
sako -m zam.ini kod.sako
sako --rygor Z:kw6 --konsola kw6 maly.sako
sako --sprawdz kod.sako
```

| Opcja | Znaczenie |
|---|---|
| `-d`, `--dane PLIK` | Arkusz danych dla `CZYTAJ`. Domyślnie stdin. Program, który ma dane w swoim pliku (po wierszu `DANE`, §4.3), czyta tylko je i nie przyjmuje danych z zewnątrz. |
| `-b`, `--beben N` | Bęben o pojemności N słów, tylko w pamięci. Znika po zakończeniu programu. Domyślnie 40k. |
| `-b`, `--beben N:PLIK` | Bęben trwały, który przechowuje dane między uruchomieniami. Na starcie wczytuje zawartość pliku, na końcu ją zapisuje. Plik krótszy niż N jest dopełniany zerami. Z dłuższego widać tylko pierwsze N słów, a reszta pliku zostaje nietknięta. |
| `-b`, `--beben R:M[:PLIK]` | Bęben „rzeczywisty”. `M` to pojemność fizyczna bębnów: `64k`, `2x32k`, `3x64k` (liczba × rozmiar) albo liczba słów. Obszar danych = `M` − `SYSTEM` − `kod`, gdzie `SYSTEM` = 23 152 (65 536 − 42 384, JL 32 `BEB`; stała polityki `SYSTEM_DRUM_WORDS`, zależy od wersji SO [G 152]), a `kod` = suma obrazów wszystkich rozdziałów kompilatora (kod, stałe, miejsca robocze, zmienne początkowe; rozdziały nakładają się w pamięci, ale każdy leży na bębnie osobno, bo jest stamtąd regenerowany [G 215]) plus dane początkowe `TABLICA` (`Image::drum_code_words`). Program na bębnie leży od końca pojemności, dane od 0 [G 240–242]. W trybie `--interpretuj` kod liczy ta sama kompilacja (bez wykonania); gdy się nie da, błąd „bęben R: wymaga programu, który się kompiluje”. Obszar danych ≤ 0, większy od `MAX_DRUM_WORDS` albo mniejszy od pliku bębna to błąd wywołania (kod 2) z bilansem w jednym wierszu: `bębny 3 × 64k = 196 608, system 23 152, kod 62 725, dane 110 731`. W `-z` zapisywany jest tekst wartości, a bilans liczy się przy uruchomieniu (przy budowaniu tylko sprawdzenie). Zdanie czołówki `BEBEN : k` [G 242] nie jest obsługiwane (ani przez interpreter, ani przez kompilator), więc nie zmniejsza obszaru. Zapis poza obszarem danych: błąd wykonania (`DRUM_OUT_OF_RANGE_IS_ERROR`). |
| `--limit S:N,K:N,C:N` | Lista po przecinku (opcję można też powtarzać; każdy rodzaj najwyżej raz). `S:` limit czasu: liczba całkowita sekund (`S:2`) albo milisekund z przedrostkiem `m` (`S:500m`), ułamek (`S:0.5`) to błąd z podpowiedzią. `K:` limit kroków (`K:20k` = 20 000; przyrostki `k` = ×1000, `M` = ×1 000 000). `C:` najdłuższe czekanie na plik bębna lub szpuli zajęty przez inny proces (jak `S:`, np. `C:5`, `C:200m`; `C:0` = nie czekaj; domyślnie bez limitu); przekroczenie przy starcie: „plik zajęty: …”, kod 2, przy `ZMIEN` błąd wykonania (kod 1). Kończy ten limit z `S` i `K`, który padnie pierwszy. `0` = bez tego limitu; goła liczba (`--limit 5`) jest błędem. Czas pracy programu nie obejmuje oczekiwania na wejście ani na blokady plików. **Interakcja:** gdy standardowe wejście jest terminalem albo pojedynczy odczyt z niego czekał na dane co najmniej 200 ms (człowiek po drugiej stronie potoku, np. ssh, socat) (dane nie z `-d` ani z `DANE`), odczyt zeruje liczniki kroków i czasu, więc `S` i `K` dotyczą odcinka między odczytami; przy szybkim potoku lub przekierowaniu z pliku (np. CGI `./program < plik`) nie zeruje, limit chroni cały przebieg. Domyślnie `S:60`, bez limitu kroków. Po przekroczeniu błąd wykonania (kod 1; w POST MORTEM przyczyna 513). Także `limit=` w `sako.ini` (np. `limit = S:2,K:20k,C:5`); wbudowywane w plik `-z`. Czas mierzy gospodarz (CLI), nie rdzeń: `RunSettings.abort` (`AbortCheck`) jest sprawdzany w `count_step` co 1024 kroki, bo `Instant` nie działa w `wasm32-unknown-unknown`; WASM go nie ustawia. Zerowanie przy odczycie ze stdin tylko gdy stdin jest terminalem (`IsTerminal`) albo odczyt czekał co najmniej `INTERACTION_WAIT_MS` = 200 ms: `ReaderInput` (CLI) przesuwa początek odmierzania czasu i ustawia `RunSettings.step_reset` (`StepReset`), a rdzeń zeruje licznik kroków przy następnym kroku. |
| `--klucze LISTA` | Klucze stolika operatora w stanie 1 dla `GDY KLUCZ`, numery 0-23 po przecinku (np. `--klucze 1,5,7`). To samo co `klucze=` w `sako.ini` (ta sama składnia, te same błędy, kod 2); ma pierwszeństwo przed plikiem, a zdanie `KLUCZE` w czołówce przed obiema. Wbudowywane w plik `-z`. |
| `--konsola TRYB` | Urządzenie programu: wyjście na stdout oraz dane ze stdin i z pliku `-d`. Wartości (z wielkością liter) `KW6`, `Kw6`, `kW6`, `kw6`; domyślnie `Kw6`, także bez opcji. To samo co `konsola=` w `sako.ini`; opcja ma pierwszeństwo. Wbudowywane w plik `-z`. Zob. §4.5.1. |
| `--rygor Z:KW6\|Z:kw6` | Rygor źródła: cały plik źródłowy musi być zapisany w KW6, litery tylko wielkie (`Z:KW6`) albo tylko małe (`Z:kw6`). Domyślnie `Z:KW6`, bez wyłączenia. To samo co `rygor=` w `sako.ini`; opcja ma pierwszeństwo. Nie jest zapisywany w pliku `-z`. Zob. §4.5.2. |
| `--sprawdz` | Tylko kompiluje program (z rygorem) i kończy: bez wykonania, bez pliku wyjściowego, bez czytania danych. Zob. §4.5.3. |
| `--postmortem` | Włącza POST MORTEM po zakończeniu programu (§5.2). |
| `-t`, `--tasma S[:N]:PLIK` | Stacja taśmowa S (`A`–`H` = stacje 0–7 albo cyfra 0–7) z kompletem szpul w plikach (§3.6); opcję można powtarzać. `N` (0–99) jest największym numerem szpuli, w analogii do `BLOK(N)` (elementy 0…N): szpule 0…N, czyli N+1 plików. Nazwa pliku szpuli `i` = `PLIK` z `i` przed ostatnim rozszerzeniem (`plik_a.xxx` → `plik_a.2.xxx`; bez rozszerzenia `plik.2`; kropka w katalogu ani początkowa kropka nazwy nie jest rozszerzeniem). `-t A:0:PLIK` = jedna szpula w `PLIK.0`. Na starcie wczytuje istniejące pliki (brak lub pusty plik = pusta szpula) i zakłada szpulę 0; zakłada szpulę 0 (blokady dynamiczne, niżej). `ZMIEN` przełącza cyklicznie 0 → 1 → … → N → 0 (dla jednej szpuli zakłada ją ponownie). `-t S:PLIK` bez liczby = jedna szpula w pliku `PLIK` bez numeru. Złe `N` (spoza 0–99, nie liczba) = błąd wywołania (kod 2). |
| `-m`, `--maszyna PLIK` | Plik konfiguracji maszyny (INI). Domyślnie `sako.ini` w bieżącym katalogu, jeśli istnieje. |
| *(domyślnie)* | **Kompilacja** SAKO→ZAM-41 ([kompilator.md](kompilator.md), etap K5): kod maszynowy na emulatorze procesora; bęben, taśmy, rozdziały, `CZYTAJ`, POST MORTEM i wielokrotne `PROGRAM` jak w interpreterze. Obraz większy niż pamięć adresowalna (32768 słów) daje błąd translacji 99 (albo „nieobsługiwane przez kompilator (K5)”, kod 3); komunikat kończy się podpowiedzią, że eksperymentalnie można spróbować `--interpretuj`. `--limit K:N` liczy rozkazy emulatora. `RunSettings::compiled` w rdzeniu, `runner::run_image` dla gotowego obrazu. |
| `--interpretuj` | Eksperymentalne: wykonanie interpreterem (jak przed M9). Z `-z` buduje `SAKOEXE1`; łączone z `--do-sas` albo `-k` to błąd wywołania. WASM i playground zostają przy interpreterze. |
| `-k`, `--kompiluj` | Przestarzałe, eksperymentalne: przyjmowane bez skutku, bo kompilacja jest domyślna. |
| `--do-sas PLIK` | Zapisuje listing SAS skompilowanego programu (składnia `ope adres [+] [*]`, etykiety `X)`, numer wiersza źródła w `/* … */`); wymusza kompilację. |
| `-z`, `--zbuduj PLIK` | Zamiast uruchomić program, buduje samodzielny plik wykonywalny z wbudowanym programem i ustawieniami (§8.3): domyślnie z kodem maszynowym (`SAKOEXE2`), z `--interpretuj` z tekstem programu (`SAKOEXE1`). |
| `--pomoc [TEMAT]` | Pomoc po polsku. Bez argumentu jeden ekran (ok. 25 wierszy, parametry pogrupowane). `TEMAT` to nazwa sekcji albo opcja, z myślnikami lub bez (`--pomoc beben`, `--pomoc --beben`, `-t`, `limit`, `ini`); `--pomoc --` wypisuje wszystkie sekcje; nieznany temat wypisuje listę tematów (kod 2). Bez argumentów `sako` wypisuje trzy wiersze (bez zdradzania języka) i kończy się kodem 2. |
| `--help [X]` | To samo po angielsku (krótka, `--help X`, `--help --`). Opcji `-h` nie ma (nieznana opcja, kod 2). |
| `--wersja` | Pierwszy i jedyny wiersz: numer wersji (`sako::VERSION`). Plik zbudowany `-z` tej opcji ani `--pomoc` nie ma. |

Plik konfiguracji opisuje „maszynę i pulpit operatora”, czyli to, co w oryginale ustawiał system albo operator:

```ini
beben = 40k            ; albo 40k:beben.bin, R:3x64k:beben.bin
klucze = 1,5,7         ; klucze pulpitu dla GDY KLUCZ (jak --klucze 1,5,7)
limit = S:2,K:20k,C:5  ; jak --limit (czas, kroki, czekanie na pliki)
postmortem = tak       ; jak --postmortem (tylko tak albo nie, inna wartość to błąd)
konsola = Kw6          ; jak --konsola (KW6, Kw6, kW6, kw6)
rygor = Z:KW6          ; jak --rygor (Z:KW6 albo Z:kw6)
```

Klucz `niweluj=` (domyślne `NIWELUJ NADMIARY`) jest planem; obecnie działa tylko zdanie czołówki. Pliki taśm: klucze `tasma_a=`…`tasma_h=` (wartość `N:PLIK` albo `PLIK`, jak `-t`; opcja `-t` ma pierwszeństwo).

- **Pierwszeństwo:** zdania czołówki programu (`KLUCZE`, `NIWELUJ NADMIARY`, `BEBEN`) mają pierwszeństwo przed plikiem konfiguracji, bo to deklaracja samego programu. Opcje wiersza poleceń (`-b`, `-d`, `--klucze`) mają pierwszeństwo przed plikiem.
- **Dialekt:** zawsze ZAM-41. Przełącznika dialektu (§6) jeszcze nie ma.
- **Liczby słów:** przyrostek `k` znaczy 1024, tak jak w źródłach (20k = 20480 słów).
- **Współbieżność i blokady (kilka procesów, np. CGI):** dostęp do `PLIK` bębna lub szpuli chroni wyłączna blokada (`File::lock`) na osobnym pliku `PLIK.lock` (tworzony, jeśli go nie ma; zostaje po zakończeniu). Blokada na samym pliku danych nie wystarcza, bo zapis jest atomowy: `PLIK.tmp` w tym samym katalogu, `sync_all`, `rename` na `PLIK`, wszystko przy trzymanej blokadzie; przerwany proces nie zostawia uciętego pliku. Bęben: blokada na cały czas działania, odczyt na starcie i zapis na końcu. Taśmy: blokowana jest tylko szpula założona na stacji. Start: szpula 0 każdego kompletu (albo jedyna szpula `-t S:PLIK`); `ZMIEN`: zdejmowana szpula jest zapisywana (jeśli się zmieniła) i zwalniana, następna blokowana i wczytywana świeżo z dysku; koniec programu: zapis i zwolnienie założonych szpul. Szpule nigdy nie założone nie są dotykane (nie powstają). Zapisywane są tylko pliki zmienione (flaga zmiany: bęben porównany ze stanem początkowym, szpula po blokach). Błąd zapisu jednego pliku nie przerywa pozostałych; wszystkie błędy są wypisywane, kod wyjścia jak dla błędu programu (1), inaczej 2. Zapis następuje także po błędzie wykonania. Kolejność blokad na starcie jest stała (bęben, stacje A–H), więc start nie powoduje zakleszczeń; przy `ZMIEN` dwa programy mogą się zakleszczyć (każdy trzyma szpulę potrzebną drugiemu), a chroni przed tym `--limit C:N`. Pliki bez `-b`/`-t` (pamięć) bez blokad. Rdzeń nie robi I/O: `ZMIEN` woła magazyn szpul (trait `ReelStore`: `reel_count`, `mount`, `unmount`; domyślnie `MemoryReelStore`, używany przez WASM i testy; CLI podłącza `FileReelStore` przez `Interp::set_reel_store` i zwalnia go `Interp::release_reels`).
- **Format pliku bębna:** słowa 24-bitowe po 3 bajty, big-endian; słowo o adresie n zajmuje bajty 3n…3n+2.
- **Format pliku taśmy:** nagłówek `SKTP`, potem rekordy big-endian: znacznik `u8` (1 MEP, 2 dane, 3 MEK, 4 MKS, 5 MKZ); MEP: 4 bajty nazwy (dopełnione spacjami), `u32` sekcja, `u32` ważność; dane: `u32` liczba słów (≤ 1024) i słowa po 3 bajty. Własny format logiczny, nie standard KO 117–122 (sumy kontrolne i nagłówki bloków pomijamy, G 157). Czasu przewijania nie symulujemy.

#### 4.5.1. Konsola (`--konsola`)

`sako` mówi wyłącznie w KW6 i nie dodaje logiki ponad ZAM-41: nie tłumaczy polskich liter, nie zamienia znaków i nie ma trybów bajtowych. `--rygor` pilnuje źródła, `--konsola` urządzenia (wejścia i wyjścia). KW6 to 64 kody, w których litery mają jeden rodzaj, a polską literę zapisuje się jako literę i `◊` (`A◊`) [G 293–297]. Dalekopisy z samymi wielkimi albo samymi małymi literami są opisane w [JL 66].

- **Wartości** (dokładnie, z wielkością liter): `KW6`, `Kw6`, `kW6`, `kw6`. Inna pisownia to błąd wywołania (kod 2) z listą wartości; w `sako.ini` komunikat zawiera nazwę pliku. Domyślnie `Kw6`, także bez opcji. CLI ma pierwszeństwo przed `sako.ini`.
- **Reguła nazw:** pierwsza litera to wielkość liter na wyjściu (`KW6`, `Kw6`: wielkie; `kW6`, `kw6`: małe). Pisownia jednolita (`KW6`, `kw6`) przyjmuje na wejściu tylko litery tej wielkości, mieszana (`Kw6`, `kW6`) obie.
- **Zakres:** wyjście programu na stdout, dane ze stdin i z pliku `-d` (także dane z `-d` zapisane w pliku `-z`). Nie dotyczy: danych po `DANE` w programie (to źródło, pilnuje ich `--rygor`), taśm, bębna, konsoli operatora ani komunikatów na stderr.
- **Wyjście:** litery na wielkie albo małe, reszta bez zmian. Przy obowiązkowym rygorze znak bez kodu KW6 nie ma skąd przyjść; gdyby jednak trafił na wyjście, to błąd wewnętrzny `sako`: program jest zatrzymywany (wspólna flaga `Fault` sprawdzana przez `AbortCheck`), komunikat `sako: błąd wewnętrzny: znak „x” spoza KW6 na wyjściu programu`, kod 1. Nie ma cichego `?`.
- **Wejście:** każdy wiersz jest sprawdzany przy odczycie (`CheckedInput`, nakładka na `ReaderInput`; wiodący BOM jest pomijany po cichu, końce wierszy `\n` i `\r\n` jak dotąd). Każdy znak musi mieć kod KW6 w jednej, kanonicznej pisowni (`kw6::to_char`: `◊` tak, `×` nie; tabulator i polskie litery nie), a litera musi mieć dozwoloną wielkość. Naruszenie zatrzymuje program, kod 1, komunikat np. `sako: stdin, wiersz 7, kolumna 3: znak „ą” spoza KW6 (--konsola Kw6)` albo `sako: dane.txt, wiersz 2, kolumna 1: znak „a” niedozwolony przy --konsola KW6 (litery tylko wielkie)`. Ten komunikat zastępuje wtórny „koniec danych”. Zły UTF-8 pozostaje błędem wywołania (kod 2).
- **`-z`:** tryb jest zapisany w ładunku (bit 5 flag, tekst jak `--konsola`); ładunek bez pola (z wersji 1.0.0) działa w trybie `Kw6`.

#### 4.5.2. Rygor źródła (`--rygor`)

- **Składnia** jak `--limit`: przełączniki `LITERA:WARTOŚĆ` po przecinku. Na razie jeden: `Z:` (znaki) z wartością `KW6` (litery tylko wielkie) albo `kw6` (tylko małe). Domyślnie `Z:KW6`, zawsze obowiązuje i nie da się go wyłączyć. Nieznany przełącznik albo wartość to błąd wywołania (kod 2) z podpowiedzią; także `rygor=` w `sako.ini`.
- **Zakres:** cały tekst pliku źródłowego sprawdzany przed parsowaniem (komentarze, `TEKST`, dane po `DANE`, wstawki SAS, czołówka), w każdym trybie: kompilacja, `--interpretuj`, `-z`, `--do-sas`, `--sprawdz` i wyliczanie obrazu dla bębna `R:`. Wiodący BOM jest pomijany.
- **Reguła:** każdy znak ma kod KW6 w jednej pisowni; litery tylko wielkie (`Z:KW6`) albo tylko małe (`Z:kw6`). Polskie litery, tabulator, `×`, `◇` i `≡` to błąd. Komunikat: `plik.sako: wiersz 3, kolumna 5: znak „ą” niedozwolony przy --rygor Z:KW6 (pisz A◊)`; kod 1 (przy `-z` jak inne błędy budowania, kod 2).
- Rygor nie jest zapisywany w pliku `-z` (sprawdza się przy budowaniu). Funkcja `sako::kw6::check_strict` jest jedynym miejscem tej reguły.
- Źródło musi więc być w KW6 wielkimi literami (`--rygor Z:kw6` dla małych), a dane i wydruk przechodzą przez konsolę `Kw6`.

#### 4.5.3. Sprawdzanie (`--sprawdz`)

Kompiluje program (z rygorem) i kończy: bez wykonania, bez pliku wyjściowego, bez czytania danych. Sukces to kod 0 i nic na stdout. Błędy jak zwykle: składnia i rygor 1, wywołanie 2, „nie obsługuje” 3. Z `--interpretuj` sprawdza to, co przyjąłby interpreter (parsowanie i przygotowanie interpretera), bez wykonania. `--sprawdz` razem z `-z` albo `--do-sas` to błąd wywołania (kod 2).

## 5. Czołówka i diagnostyka [10]

### 5.1. Które zdania czołówki obsłużyć [10 §1–2, §6]

| Zdanie | Obsługa | Uwagi |
|---|---|---|
| `PROBLEM`, `PROGRAM`, `SAKO`, `TYTUL`, `NAZWA`, `PROBLEM : SAKO, PROGRAM, ZAKO` | rozpoznać i **zignorować** (środowisko zewnętrzne); `TYTUL` opcjonalnie do nagłówka | poprawny nagłówek JL: [testy w tests/from-books/programy/](../tests/from-books/programy/) |
| Wejścia/wyjścia `0 = PCTP (CTP1, DM2C)`, `wy:0 = pdw(…)` | rozpoznać; mapować `0–15` na strumienie `Host` | domyślnie `0 = stdin/stdout` [G 232] |
| `NIWELUJ NADMIARY : TAK/NIE` | **obsługa pełna** — przełącznik zachowania Float48 (§3.2); domyślnie NIE [10 §6 pkt 2] | domyślna wartość z pliku konfiguracji (`niweluj=`, §4.5), czołówka ma pierwszeństwo |
| `KLUCZE : n,m,…` | **obsługa pełna** — 24-bitowy rejestr kluczy (`GDY KLUCZ`) | domyślnie z pliku konfiguracji (`klucze=`, §4.5), czołówka ma pierwszeństwo; PO 3.6 (numeracja bitów) |
| `LIKWIDUJ STOP` | pominąć (w CLI nie ma operatora) | |
| `POST MORTEM`, `CHOWAJ SLOWNIKI` | jeden tryb diagnostyczny (§5.2) | |
| `OPISZ PROGRAM` | opcjonalnie: wypisać opis rozdziału (JL 4, 6, 8) | M5+ |
| `IGNORUJ BLEDY` | tłumi ostrzeżenia translacji (215, 216, 223, 226) i 71 [PO 8.1] | |
| `MINIMALIZUJ`, `WYMAGANY BEBEN`, `BEBEN` | `WYMAGANY BEBEN` ustawia pojemność bębna; reszta ignorowana | |
| `TRANSLACJA`, `ZAPISZ`, `KONIEC`, `POBIERZ` | `TRANSLACJA` = zwykłe wykonanie programu; pozostałe (biblioteka na taśmie) poza M6 | [10 §2.5] |
| `OGRANICZ`, `INFORMUJ`, `WEOT` (JOM) | ignorować | niezdefiniowane w G (PO 8.3) |

W trybie bez czołówki (czysty program SAKO, domyślnie w playgroundzie): czołówka syntetyczna z opcji CLI (`header = optional`, przełącznik z §6).

### 5.2. Błędy wykonania i POST MORTEM [10 §3, §6; G 286–290, 386–390]

- **Błędy miękkie w CLI:** program liczy dalej (kod wyjścia 0), a po zakończeniu CLI wypisuje na stderr każdy w postaci `****…** KK (wiersz N)` (64 gwiazdki, kod). Oryginał drukował je w chwili błędu na wyjściu programu; stdout zostawiamy czysty, żeby nie mieszać wyniku z diagnostyką. WASM zwraca je w polu `soft`.
- **Limit wydruku w WASM:** `sako_run` ma parametr `max_output` (bajty; `0` = 1 MB). Po przekroczeniu reszta wydruku jest odrzucana, wynik ma błąd `kind: "limit-wyjscia"`, a strona zastępuje worker nową instancją (pamięć WASM nie maleje). Bęben w WASM i `-b` mają górną granicę 2^23 słów (adresy Int24).
- **Dane z `-d`/stdin:** BOM UTF-8 na początku jest usuwany; niepoprawny UTF-8 to błąd wywołania (kod 2, komunikat), a nie cichy koniec danych.
- **Komunikat błędu wykonania:** 64 gwiazdki, dwuliterowy kod (Dodatek H), opcjonalnie nazwa funkcji/numer wiersza, na bieżącym wyjściu programu [10 §6 pkt 4; G 288, 386]. Podział kodów na „kontynuuj” (z wartością zastępczą) i „stop” (przyczyny 0, 2, 3, 62, 77) zgodnie z tabelą §3.2 rozdz. 10 — **tabela w kodzie jako `const KODY: &[(&str, Action, ...)]`** generowana z dokumentu, żeby się nie rozjeżdżała.
- Błąd stałoprzecinkowy: tylko wskaźnik nadmiaru (`GDY BYL NADMIAR`), bez komunikatu.
- **Zakończenie programu:** `STOP etykieta` → `PRZYCZYNA ZAKONCZENIA: STOP 1A`; dojście do `KONIEC` bez `STOP` → traktować jak `STOP` z przyczyną (domyślnie ostrzeżenie), PO 3.1; błąd twardy → numer z Dodatku L [G 396–397].
- **POST MORTEM [wniosek]:** po zakończeniu wypisz przyczynę i wartości zmiennych (nazwa, wartość, dla bloków do 15 elementów, [10 §6 pkt 2–3]). Adresów nie ma sensu odtwarzać dosłownie, bo kod jest poza pamięcią; opcja `--postmortem=addr` drukuje adresy płaskiej przestrzeni wg `mem_base`. Układ wydruku (nagłówek `ZAM 41 - SO 141…`, słownik etykiet) — opcjonalny `--sysprint`, wzorzec: wydruki JL (PO 4.10).

### 5.3. Błędy translacji [10 §3.1; G 377–382]

- **Format czteropolowy** (`ROZDZIAL n`; etykieta/`POCZ`, wiersz względny, `BLAD n`, `GLOW/CZOL/*NAZ`) [10 §6 pkt 5; G 377], drukowany przed wykonaniem; program z błędem składni **nie jest wykonywany** (grupy 2–3 sprowadzone do tego).
- Numery Dodatku G stosujemy tam, gdzie reguła jest jednoznaczna: 1 (wiersz > 120), 2 (przeniesienie niedozwolone), 10/26/31/75/95 (`POWTORZ`/etykiety), 21–24, 27–30, 33, 36–38, 71, 77, 78, 98, 101 [06 §10.3; 05 §13; 08 §11]. Błędy bez przypisanej reguły (kody 200–251 taśmy/czołówka) — numer najbliższy lub `0`, z opisem tekstowym. Lista numerów jako `enum TransErr` z mapą na teksty z G 378–382.
- **Przesunięcie o nazwę bloku** (`K [ K * A`, `(-A)`) czyta element zerowy `A (0,…,0)` [G 38, 06 §3.7], jak nazwa bloku jako operand; wcześniej czytało osobną zmienną prostą. Blok ułamkowy: błąd translacji 38; blok formalny podprogramu: błąd 37 „element bloku formalnego wystąpił bez indeksów” [G 195, 380] (kontrola w `check_shifts`; poza przesunięciem opuszczenie indeksów bloku formalnego nie jest dziś zgłaszane).

---

## 6. Przełączniki dialektu i decyzje P1

### 6.1. Przełączniki [12 §5]

Struktura `Config { dialect, … }` ładowana z `--dialect`, z czołówki i z trailera pliku wykonywalnego (§8.3). Wartości domyślne = **ZAM-41**.

| Przełącznik | ZAM-41 (domyślne) | ZAM-2 | Rozdz. |
|---|---|---|---|
| `fraction` | zmiennoprzecinkowy 48 b, mantysa 38 b (§3.2) | stały przecinek 35 b ze skalą (stan globalny) | 03 |
| `int_range` | ±8 388 607 | ≤ 131071 | 03 |
| `scale_stmts` | pomijaj jako komentarz; `SKL` błąd | wykonuj | 03, 06 |
| `unary_minus` | obejmuje całe wyrażenie (G 56–57) | wiąże pierwszy iloraz (W2 def. 27) | 04 §2.4a |
| `plus_minus_levels` | `-` wyżej niż `+` | jeden poziom | 04 §2.4b |
| `mul_div_levels` | dwa poziomy (`◊` ściślej niż `/`) | dwa poziomy; JL §8.2.9: jeden — [sprzeczność] | 04 |
| `mul_sign` | `◊`, opcjonalnie `x`, `×`; `*` potęga | `×`, `x`, `*` | 02, 04 |
| `zero_pow_zero` | `0*0` = 1 | błąd | 03 |
| `round_frac_to_int` | zaokrąglenie do całości, potem obcięcie | zaokrąglenie | 03 |
| `overflow` | wskaźnik całkowity + osobne błędy zmiennoprzecinkowe | jeden wskaźnik | 03, 05 |
| `relations` | `>`/`]`, `=`; zero=zero (`>` fałsz, `=` prawda) | `>`, `=`; przez `A-B` | 04 §6 |
| `word_bits` | 24/48 | 18/36 | 04 §5 |
| `keys` | 24 | 36 | 05 |
| `char_code`, `eol` | KW6, LF | Ferranti/dalekopis, CR | 02 |
| `line_limit` | 120 znaków istotnych (błąd 1) | brak; wydruk 69 | 02, 07 |
| `comment_markers` | `K)`, `:` | `K)` | 02 |
| `print_format` | `(a1[,a2[,a3]])`, wykładnicze `E±dd`, `STRONA` | `(I[.J])`, pole za małe → stop | 07 |
| `drum_unit` | słowo krótkie (ułamkowa = 2) | słowo długie (1 miejsce) | 09 |
| `tapes` | `OTWORZ…ZMIEN`, `CHR`, `BTM` | błąd translatora | 09 |
| `chapters` | numer ≤ 32000; `KONIEC ROZDZIALU` pomijany | numer ≤ 99999; wymagane | 05, 08 |
| `functions_set` | pełny Dodatek B | podzbiór | 04 |
| `header` | czołówka opcjonalna w interpreterze (dla zgodności: rozpoznawana) | brak | 10 |
| `sas_inserts` | błąd/ostrzeżenie (§1.2) | poza zakresem | 13 |
| `multi_assign`, `F()=` | dozwolone | błąd | 05 |

**Stan w kodzie:** struktury `Config { dialect, … }` i przełącznika dialektu jeszcze nie ma. Interpreter działa wyłącznie jako ZAM-41, a odpowiednie rozstrzygnięcia są wpisane na stałe w lekserze, parserze i arytmetyce. Tabela wyżej jest planem trybu ZAM-2 (M7). Zasada [12 §5]: co nie ma w tabeli, działa jak ZAM-41. ZAM-2 (stały przecinek ze skalą, 18-bitowe całkowite) wymaga osobnego backendu liczb, więc rdzeń nie zakłada `Flt48` w typach AST. **[propozycja]** na start `Value { Int(Int24), Flt(Flt48) }` (tak jest w kodzie), a backend ZAM-2 dołożony jako `Value::Fx(...)` bez refaktoru AST.

### 6.2. Stałe polityki w kodzie

Niepewne reguły (`[wniosek]`, `[sprzeczność]`, pytania otwarte) są w kodzie nazwanymi stałymi z komentarzem `// PO x.y`, a nie rozsianymi założeniami. Zmiana decyzji to zmiana jednej stałej i ponowny przebieg testów z książek. Stałe nie leżą w jednym module `policy.rs`, tylko przy kodzie, którego dotyczą. Ścieżki względem `crates/sako/src/`.

**Przełączniki polityki** (wartość domyślna = decyzja przyjęta do czasu dowodów):

| Stała | Plik | Domyślnie | Co robi | PO / rozdział |
|---|---|---|---|---|
| `OVERFLOW_POLICY` | `num/int24.rs` | `TruncateMagnitude` | wynik całkowity poza ±8 388 607: moduł mod 2^23, znak bez zmian, wskaźnik nadmiaru (jak `DOA` w KO; inne: `Wrap24` dopełnieniowo, `Saturate`, `Zero`) | PO 1.2; 03 §2.3, §7.1 |
| `ROUNDING` | `num/flt48.rs` | `HalfUp` | zaokrąglanie mantysy wyniku działań: do najbliższej, połówka w górę co do modułu (inne: `Truncate`) | PO 1.1; 03 §3 |
| `DBL_ROUNDING` | `num/dbl.rs` | `HalfUp` (= `ROUNDING`) | zaokrąglanie wyniku `DOD`/`MND`/`DZD` i stałych do 84 bitów mantysy | PO 1.12; 03 §8.2 |
| `DBL_SIGNIFICANT_DIGITS` | `num/decimal.rs` | `24` | `DRD`: wartość najpierw do 24 cyfr znaczących (połówka w górę), reszta pola zerami (G 319: do 27) | PO 1.12; 03 §8.4 |
| `NEG_HALF` | `num/flt48.rs` | `AwayFromZero` | ujemna połówka przy przypisaniu ułamkowa → całkowita: −7,5 daje −8 (inne: −7) | PO 1.3; 03 §3 |
| `SGN_ZERO_GIVES_ZERO` | `interp/mod.rs` | `false` | `SGN(X,Y)` dla `Y = 0` daje `+\|X\|`, a nie 0 (źródła milczą) | brak numeru; 04 §4.2, G 304 |
| `DECLARE_AFTER_USE_IS_ERROR` | `interp/mod.rs` | `true` | `CALKOWITE : Z` po użyciu `Z` odrzuca program. G 65 (06 §2.3) mówi o dwóch różnych wielkościach, ale nazywa przykład błędnym („błąd programisty”), SB 36: „musi być przed użyciem”, a przypadki z książek (`g-deklaracje` #10, `sb-czytaj` #3) oczekują odrzucenia, więc zostaje `true`. `false` (zaimplementowane, `versions.rs`): przejście po parsowaniu przepisuje użycia zmiennych prostych sprzed pierwszej deklaracji w jednostce (tekstowo, osobno w programie głównym i każdym podprogramie) na osobną nazwę ułamkową; dalej typ z `declared` bez zmian. Bloki, funkcje i nazwy formalne po użyciu nadal błąd [G 68, G 80] | brak numeru; 06 §2.3, G 65, SB 36 |
| `JUMP_INTO_LOOP_IS_ERROR` | `interp/mod.rs` | `true` | skok z zewnątrz na zdanie wewnątrz zasięgu `POWTORZ` (za `*)`) jest błędem wykonania; `false` = bez kontroli, pętla biegnie na resztkowej wartości zmiennej | G 94 wniosek 4, G 98; 05 §6.2 |
| `KONIEC_WITHOUT_STOP_IS_ERROR` | `interp/mod.rs` | `false` | dojście do `KONIEC` bez `STOP` kończy program normalnie; `true` = błąd | PO 3.1; 05 |
| `STOP_WITHOUT_LABEL_ALLOWED` | `parser/mod.rs` | `false` | `STOP` bez etykiety jest błędem składni (dialekt M22 by go dopuścił) | PO 3.5; 05 |
| `RECURSION_IS_ERROR` | `interp/units.rs` | `true` | wywołanie aktywnego podprogramu to błąd wykonania; `false` jest niemożliwe w modelu ramek statycznych | PO 6.1; 08 §4.8 |
| `STRICT_TYPES` | `interp/units.rs` | `true` | niezgodność całkowita/ułamkowa argumentu, wyniku lub funkcji jest błędem (G nie sprawdza, maszyna przenosi bity); bez kontroli dla bloków formalnych z listy `JEZYK SAS` (PO 10.8) | PO 6.2; 08 §11 pkt 8 |
| `UNSET_VALUE_IS_ERROR` | `interp/units.rs` | `true` | funkcja bez przypisanej wartości przed `WROC` daje błąd (G: wartość nieokreślona) | 08 §11 pkt 9, G 207 |
| `OUT_OF_POOL_IS_ERROR` | `interp/memory.rs` | `true` | dostęp do słowa poza całą pamięcią programu jest błędem (przyczyna 511); `false` = odczyt 0, zapis pomijany | 06 §10.2, G 70 |
| `IL_IS_FATAL` | `interp/memory.rs` | `false` | zła liczba danych bloku (`IL`) jest błędem miękkim, program liczy dalej (G 388); `true` = kończy program | 07 §5 |
| `DRUM_OUT_OF_RANGE_IS_ERROR` | `interp/drum.rs` | `true` | adres bębnowy poza pojemnością to błąd wykonania; `false` = zapis pomijany, odczyt zera | PO 7.4; 09 §1.5 |
| `TAPE_ERROR_IS_FATAL` | `interp/tape.rs` | `false` | `XZ`/`XP`/`XC` po zdaniu taśmowym (G 390) są błędami miękkimi, program bada `CHR`; `true` = kończą program | PO 7.2; 09 §3 |
| `SAS_FLOAT_TRAPS_SAKO` | `interp/sas.rs` | `true` | słowa 4 i 5 obszaru SO skaczą do pułapek gospodarza, które zgłaszają `ZN`/`ZP`/`ZZ` jak w wyrażeniu; `false` = `STO 504`/`STO 505` | PO 10.5; 13 §8 |
| `SAS_SHARES_OVERFLOW` | `interp/sas.rs` | `true` | wskaźnik nadmiaru SAKO i rejestr N to jedna wielkość (kopiowanie przy wejściu i wyjściu wstawki); `false` = niezależne | PO 10.6 |
| `SAS_LIST_CUMULATIVE` | `interp/sas.rs` | `true` | lista `JEZYK SAS` obowiązuje w dalszych wstawkach tekstu; `false` = tylko w swojej | PO 10.2; G 178 |
| `SYS_WORDS` | `interp/sas.rs` | `856` | słowa obszaru SO przed kodem wstawek i polem bloków | JL 32 |
| `INDIRECT_LEVELS` | `zam41/cpu.rs` | `6` | najdłuższy łańcuch adresowania pośredniego; dłuższy = rozkaz nielegalny (512) | PO 11.2; ARCH §4 |
| `DEFAULT_ERROR_CAUSE` | `interp/system.rs` | `511` | przyczyna zakończenia dla błędów bez kodu w Dodatku H („nielegalny rozkaz”) | PO 4.10; 10 §3.3 |

**Limity** (nie są wyborem dialektu, ale mają ustalone wartości):

| Stała | Plik | Wartość | Znaczenie |
|---|---|---|---|
| `MAX_SIGNIFICANT` | `source.rs` | 120 | znaki istotne w wierszu; więcej to błąd translacji 1 (PO 9.1: wykładnia „istotnych”) |
| `MAX_CHAPTERS` | `interp/units.rs` | 50 | rozdziały programu; więcej to błąd translacji 89 [G 381] |
| `MAX_NESTING` | `parser/mod.rs` | 256 | zagnieżdżenie wyrażeń i zdań (ochrona stosu) |
| `MAX_POOL_WORDS` | `interp/memory.rs` | 4 Mi słów | rozmiar pola bloków i tablic (błąd translacji 21); źródła granicy nie podają |
| `DEFAULT_TAPE_WORDS` | `interp/tape.rs` | 3 300 000 | pojemność pustej szpuli w słowach danych (ok. 10 mln znaków, KO 32); przekroczenie daje `CHR = 1` (PO 7.6) |
| `TAPE_BLOCK_WORDS` | `interp/tape.rs` | 1024 | maks. słów danych w bloku TM (G 157, PO 7.3) |
| `DEFAULT_DRUM_WORDS` | `interp/drum.rs` | 40 · 1024 | domyślna pojemność bębna; zmienia ją `-b` / `beben=` |
| `DEFAULT_MAX_STEPS` | `interp/mod.rs` | 50 000 000 | domyślny limit kroków biblioteki i WASM (ochrona przed pętlą nieskończoną); po nim błąd, kod wyjścia 1. CLI go nie używa: bez `K:` kroków nie limituje, a ochroną jest domyślne `S:60` |
| `KEY_COUNT` | `interp/mod.rs` | 24 | klucze pulpitu 0–23 (`GDY KLUCZ`) |
| `POST_MORTEM_BLOCK_LIMIT` | `interp/system.rs` | 15 | elementów bloku w POST MORTEM [G 290] |
| `MAX_WIDTH`, `MAX_PARAM` | `interp/format.rs`, `num/decimal.rs` | 50 | największa szerokość pola i parametr `DRUKUJ` |

Pozostałe `// PO` w komentarzach (np. PO 1.4, 1.5, 2.4, 4.5, 4.6, 4.12) opisują zachowanie wpisane na stałe w kodzie, bez przełącznika.

**Zmienne w czasie wykonania** (nie stałe): `NIWELUJ NADMIARY : TAK/NIE` z czołówki (`OverflowMode`, domyślnie `NIE`), klucze (`KLUCZE` w czołówce lub `klucze=` w `sako.ini`), pojemność bębna i `POST MORTEM`.

### 6.3. Decyzje P1: stan wdrożenia

Poprzednia wersja dokumentu zakładała przełączniki o nazwach `mant_round`, `int_overflow_value`, `eval_order`, `uninit`, `mem_mode`, `div0_mode` i podobne oraz moduł `policy.rs`. Ich nie ma. Faktyczny stan:

| Pytanie (PO) | Decyzja domyślna | W kodzie |
|---|---|---|
| **1.1** zaokrąglanie mantysy | do najbliższej, połówka w górę co do modułu | stała `ROUNDING`; wariant `pao_z` z KO nie istnieje |
| **1.2** wartość po nadmiarze całkowitym | zawinięcie 24-bitowe + wskaźnik | stała `OVERFLOW_POLICY` |
| **1.3** ujemne połówki c←u | od zera (−8) | stała `NEG_HALF` |
| **1.4** `ENT`, `MOD` dla ujemnych | obcięcie ku zeru | na stałe, bez przełącznika |
| **1.5** `/0`, `NIWELUJ` | `ZZ` zawsze; całkowite: nadmiar | na stałe |
| **1.6** niedomiar | `NIWELUJ: TAK` → zero, `NIE` → komunikat `ZP` | czołówka `NIWELUJ NADMIARY` |
| **1.7**, **1.10** zero ułamkowe, zakres literału | kanoniczne `+0`; ±8 388 607 | na stałe |
| **2.1**, **2.2** minus, `◊` i `/` | reguła G dosłownie | na stałe w parserze |
| **2.3** kolejność obliczania | lewa → prawa | na stałe |
| **2.4** `PWK(x<0)`, `ARC`, `SUM`/`ILN` | `AP`; `ARC ∈ [0,2π)`; `ILN` od 1 | na stałe (`num/elem.rs`; `SUM`/`ILN` w `interp/mod.rs`: `eval_sum`) |
| **3.1** `KONIEC` bez `STOP` | normalne zakończenie | stała `KONIEC_WITHOUT_STOP_IS_ERROR` |
| **3.2** inicjalizacja przy wspólnym `* *)` | zewnętrzna pierwsza | na stałe |
| **3.3** / **5.3** `SKOCZ WEDLUG`, indeksy | `0..n`, poza = błąd; indeks poza pamięcią = błąd | na stałe; `OUT_OF_POOL_IS_ERROR` (nie ma trybów `compat`/`safe`) |
| **4.1** zaokrąglanie `DRUKUJ` | 12 cyfr znaczących połówką w górę, dokładnie dziesiętnie | na stałe (`num/decimal.rs`) |
| **4.2–4.4** druk G (błędy składu) | reguła z 07 §8.2 | spór widać w testach z książek jako znane niezgodności (§7.2), mechanizmu `xfail` nie ma |
| **5.1** niezainicjowane | zera | na stałe |
| **6.1** rekurencja | błąd | stała `RECURSION_IS_ERROR` |

Dla odróżnienia od tabeli §6.1 (plan trybu ZAM-2): pozycje „na stałe” można zamienić na przełączniki dopiero wtedy, gdy źródła rozstrzygną dane pytanie.

---

## 7. Testy

### 7.1. Piramida

1. **Jednostkowe — arytmetyka bitowa** [03 §11 „Przypadki testowe”; G 27–29, 31]:
   - Int24: wzorce `00000000`/`40000000` (±0), `37777777`/`77777777` oktalnie (±8 388 607), nadmiar `I = 10*8/102`-podobne (T29), `MOD`/`DIV` przez 0.
   - Flt48: tabela transpozycji G 29 (`0,1 → 3146.3146… | 14531400…`), zero `…4000.0377`, 2^255·(1−2^−38), 2^−255; normalizacja; zaokrąglenie 1 ulp; konwersje c↔u.
   - **Property tests** (`proptest`): `unpack(pack(x)) = x`; `a+b = b+a`; `(a◊b)/b ≈ a` w tolerancji 2 ulp; porównanie z implementacją referencyjną w `BigRational` (zaokrąglenie do 38 bitów) dla losowych par.
2. **Jednostkowe — parser:** drzewa wyrażeń w trybach `unary_minus`/`plus_minus_levels` [04 §2.4]; rozstrzyganie zwrot/przypisanie (`GDYA=B:1,INACZEJ2` vs `STOP=3`) [11 §5]; zwroty ze spacjami; nazwy 4/3 znaki.
3. **Formatowanie:** test **ściśle znak po znaku** na testach z G w [tests/from-books/drukuj/](../tests/from-books/drukuj/), [tekst/](../tests/from-books/tekst/) i [wejscie/](../tests/from-books/wejscie/) (porównanie `ścisłe`, spacje na końcu oznaczone `|`) oraz programach G 114–136 w [programy/](../tests/from-books/programy/); przypadki spornych błędów druku (PO 4.2–4.4) jako `xfail` z komentarzem. Dodatkowo testy algorytmu §8.2 rozdz. 07: `-3.15→-3.2` (a2=1), `9.995→10.00`, `24.789→24.79`.
4. **Korpus programów** [tests/from-books/programy/](../tests/from-books/programy/): 14 programów JL z wydrukami maszynowymi (porównanie po **normalizacji spacji**, token po tokenie; pomijanie nagłówka systemu, słownika etykiet i adresów post mortem), 25 programów SB i 7 krótkich programów G (wydruki „w tekście”, rygorystycznie tylko to, co jest ściśle oznaczone). Dane z sekcji Dane testu.
5. **Różnicowe (w przyszłości):** wyjście interpretera = wyjście emulatora ZAM-41 na tym samym SAS.

### 7.2. Harness korpusu

`crates/sako/tests/from_books.rs` wczytuje wszystkie `tests/from-books/**/*.sako.md` (format: [tests/from-books/README.md](../tests/from-books/README.md); czytnik plików to crate `sako-testfile`), uruchamia interpreter dla każdego przypadku i porównuje wydruk według metadanej `porównanie` (`ścisłe` | `spacje-luźne`). Raport (`cargo test --test from_books -- --nocapture`) liczy przypadki zgodne, niezgodne (z pierwszą różnicą), z błędem parsera i nieobsługiwane. Znane niezgodności są wpisane w teście jako lista oczekiwanych; test pada, gdy przypadek spoza listy przestanie przechodzić. Niezgodność wskazująca na pytanie otwarte to *wynik badawczy* (dowód do przełączenia decyzji), nie awaria. **[plan]** Skrypt `--sweep policy`, uruchamiający korpus dla kombinacji stałych z §6.2, nie powstał.

### 7.3. Tolerancje

- Wydruki JL zawierają funkcje elementarne (`SIN`, `LN`, `EXP`, `PWK`): porównywać z tolerancją ostatniej drukowanej cyfry (±1) dopóki `funcs = correct` (§3.3); pozycje rozbieżne raportować osobno (wskazówka o algorytmie biblioteki).
- Testy uruchamiać w środowisku z toolchainem Rusta (zob. R9).

---

## 8. Struktura repozytorium i kamienie milowe

### 8.1. Układ (workspace Cargo)

Faktyczny układ jest prostszy niż pierwotna propozycja (osobne crate'y `sako-num`, `sako-syntax`, `sako-sema`, `sako-vm`, `sako-io`, `sako-config`). Rdzeń to **jeden crate `sako` bez zależności zewnętrznych**, podzielony na moduły; granice dawnych crate'ów odpowiadają modułom:

```
Cargo.toml                   # workspace
crates/
  sako/                      # biblioteka: interpreter (bez zależności zewnętrznych)
    src/
      runner.rs              # RunSettings, run_program, RunOutcome (wspólny dla CLI i WASM)
      source.rs              # przygotowanie wierszy, czołówka, dane po DANE
      kw6.rs                 # kodowanie znaków KW6
      lexer.rs, ast.rs
      parser/                # mod.rs (ParseError, Cur, wejścia), expr.rs (shunting-yard),
                             #   stmt/ (zdania; grupy zwrotów), tests.rs
      num/                   # int24, flt48, decimal (formatowanie i czytanie liczb),
                             #   octal, elem (funkcje elementarne); bez I/O
      interp/
        mod.rs               # Value, struktura Interp, konstruktor, settery, reeksporty
        error.rs             # RunError, ErrorKind, Termination, SoftError
        analysis.rs          # analiza statyczna: czołówka, deklaracje, etykiety, POWTORZ
        typecheck.rs         # kontrola typów i składni wyrażeń (błędy translacji)
        eval.rs              # obliczanie wyrażeń: RPN, SUM/ILN, funkcje standardowe
        exec.rs              # run, exec_stmts (pętla zdań), skoki, POWTORZ
        io_stmts.rs          # DRUKUJ/TEKST/CZYTAJ: wydruk wartości, czytanie liczb
        stmt_walk.rs         # przechodzenie po zdaniach AST (nazwy, wyrażenia)
        memory.rs            # płaska pamięć, bloki, tablice, struktury
        units.rs             # podprogramy, funkcje, PODSTAW, rozdziały
        drum.rs              # bęben
        system.rs            # czołówka, przyczyna zakończenia, POST MORTEM
        sas.rs               # wstawki SAS: układ pamięci, wykonanie na Cpu, mapowanie Stop
        format.rs, io.rs     # DRUKUJ/CZYTAJ; traity Input i Output
      zam41/                 # opcodes.rs (tabela rozkazów), cpu.rs (Cpu::step, Stop), cpu/tests.rs
      sas/                   # parser i asembler wstawek: parse, Insert, SasError (lex, addr, number)
    tests/                   # from_books.rs, robustness.rs, smoke_*.rs
  sako-cli/                  # program `sako`: main.rs (opcje), ini.rs (sako.ini)
  sako-testfile/             # czytnik plików tests/from-books/*.sako.md (tylko testy)
tests/from-books/            # programy z książek z oczekiwanymi wydrukami
```

Wspólny runner (`runner.rs`): `run_program(src, &RunSettings, input, out, reels) -> RunOutcome`. `RunSettings` (`Default`): limit kroków, pojemność i zawartość bębna, POST MORTEM, klucze. `input` to domknięcie tworzące wejście dopiero wtedy, gdy program nie ma danych po `DANE`; `reels` to opcjonalny `Box<dyn ReelStore>`. `RunOutcome` zawiera wynik z fazą błędu (`Phase`: wywołanie, składnia, translacja, wykonanie), błędy miękkie, komunikaty konsoli, końcowy stan bębna (gdy podano jego zawartość) i błędy zdejmowania szpul. Pliki, blokady i kody wyjścia zostają w CLI, JSON w WASM. Błędy miękkie zgłasza jedna metoda `Interp::soft`, a `ParseError` zamienia się w `RunError` przez `From`.

Zależności w rdzeniu: `num` ← `lexer`/`parser` ← `interp`. Moduł `num` nie zależy od reszty, więc można go później wydzielić do osobnego crate'a (np. dla emulatora ZAM-41) bez zmian logiki. Czołówka (`system.rs`), konfiguracja maszyny (`ini.rs` w CLI) i polityki (§6.2) nie mają osobnych crate'ów. Analiza statyczna (tablica symboli, etykiety, `POWTORZ`, przydział pamięci) jest częścią `interp`, nie osobnym przejściem `sema`. Pozostałe komponenty z §2 i §8.3 (plik wykonywalny, taśmy) są planem.

### 8.2. Kamienie milowe (S ≈ dni, M ≈ 1–2 tygodnie, L ≈ miesiąc; kolejność nie zakłada zespołu)

| Mk | Zakres | Odbiór (test) | Złożoność |
|---|---|---|---|
| **M1** | preprocess (wiersze, przeniesienia, komentarze), lekser, parser wyrażeń i zdań podstawowych (przypisanie, `SKOCZ DO`, `GDY`, `STOP`, `KONIEC`), **Int24**, **`DRUKUJ` całkowite** `(a1)`, `TEKST`, `LINIA`, `SPACJA`; CLI `run`; harness korpusu (tylko pliki całkowitoliczbowe) | fragmenty G `DRUKUJ (n)`, `TEKST`, `LINIA`, `SPACJA` ściśle | **M** |
| **M2** | **Flt48** (add/mul/div/konwersje, nadmiar/`NIWELUJ`), literały dziesiętne, `DRUKUJ (a1,a2[,a3])` wg §8.2, `ENT`, `ABS`, `MOD`; `CZYTAJ` zmiennych prostych | G-114, tabele G 29; JL-106 (przykład 01) | **L** (bitowa poprawność, rozstrzyganie P1.1) |
| **M3** | `POWTORZ`/`*)`, `GDY BYL NADMIAR`, `GDY KLUCZ`, `SKOCZ WEDLUG`, `CALKOWITE`, `BLOK`/`TABLICA`/`TABLICA OKTALNA`, `STRUKTURA`, przypisanie wielokrotne, `CZYTAJ`/`DRUKUJ` bloków, płaska pamięć z aliasami; funkcje elementarne `correct`; pętle ułamkowe | JL-110…JL-135 (przykłady 2–8), SB pierwsze 10 | **L** |
| **M4** | podprogramy (ramki statyczne, funkcje formalne, `PODSTAW`, `WROC`), rozdziały (`IDZ DO ROZDZIALU`), `OPISZ PROGRAM`, POST MORTEM, kody błędów wykonania (Dodatek H), błędy translacji; bęben (`PISZ NA BEBEN`/`CZYTAJ Z BEBNA`) | JL-143 (10), JL-147 (11), JL-139 (09), przykłady z rozdziałami | **L** |
| **M5** | **WASM + playground** (`sako-wasm`, `web/`: edytor, pole danych, wyjście, krokowanie, widok zmiennych), brak blokowania (`run(max_steps)`) | uruchomienie JL-106 w przeglądarce, ten sam wydruk co CLI (test porównawczy w Playwright) | **M** |
| **M6** | **Plik wykonywalny z osadzonym programem** (§8.3), taśmy magnetyczne (`OTWORZ`…), wstawki SAS „whitelista” | `sako -z prog prog.sako && ./prog` daje wydruk | **S–M** |
| M7 | tryb ZAM-2 (`Arith` stałoprzecinkowy ze skalą, W2) | przykłady W2 (brak w korpusie — najpierw przygotować) | **L** |
| M8 | dwuprecyzja `DOD…ABD`, `CZD/DRD` | G 314–319 | **M** |
| M9 | kompilator SAKO→SAS + asembler + emulator ZAM-41; interpreter jako oracle ([kompilator.md](kompilator.md)) | testy różnicowe | **L+** |

**Stan: M1–M4 zrobione.** Co z zakresu pominięto lub odłożono:

- **M1, M2:** w zakresie. Nie ma osobnego polecenia `run`; CLI to jedno polecenie `sako` (§4.5).
- **M3:** w zakresie. Funkcje elementarne są liczone dokładnie, bez dostępu do biblioteki ZAM-41, więc ostatnia cyfra wydruków `SIN`, `LN` itd. może się różnić od maszynowych (R2).
- **M4:** są podprogramy, rozdziały, bęben, POST MORTEM, kody błędów wykonania i błędy translacji. Pominięte: `OPISZ PROGRAM` (zdanie czołówki jest rozpoznawane i pomijane, opis nie jest wypisywany), pozostałe zdania czołówki poza `PROBLEM`, `URUCHAMIANIE`, `KLUCZE`, `NIWELUJ NADMIARY`, `POST MORTEM` (pomijane), format czterolinowy błędów translacji i słownik etykiet w POST MORTEM, adresy zmiennych w POST MORTEM (`ADR` zwraca już adresy maszynowe, §3.7). Taśmy magnetyczne (`OTWORZ` itd.) kończą się błędem „nieobsługiwane”, kod wyjścia 3 (zakres M6).
- **Odbiór:** testy z książek: 127 z 152 przypadków zgodnych, 15 z niezgodnym wydrukiem, 10 odrzuconych przez parser (zob. README). Część JL-139…JL-155 wciąż się różni.
- **M8** (dwuprecyzja) zrobione: typ `Dbl` (4 słowa, mantysa 84 bity, arytmetyka na `u128`, bez `f64`), funkcje `DOD ODD MND DZD IKD IDK ABD` na blokach przez nazwę (`(*A) = DOD (*B,*C)` i `DOD (*B,*C,*A)`), `CZD` (kod powrotu wg G 315) i `DRD` (parametry `I,J,K,S`, `PODSTAW : DRD (…)`), tabela G 319 (03 T44) w testach. Ograniczenia: `CZD` trzyma resztę wiersza wejścia we własnym buforze, więc następny `CZYTAJ` jej nie widzi; argumenty tylko jako nazwy bloków (bez `ADR`-owych elementów większych bloków); układ spacji `S` i wartość `ABD` to rekonstrukcje (PO 1.12). W korpusie z książek nie ma przypadków dwuprecyzji.
- **M5** (WASM, playground) zrobione; **M7** (ZAM-2) jest w planie.
- **M6: zrobione** (plik wykonywalny §8.3, taśmy; wstawki SAS pierwotnie tylko rozpoznawane, wykonanie dodane później: etap 1 z §3.7).
  - *Taśmy* [09 §2, G 157–173, 389–390]: `OTWORZ` (`a`, `a,x`, `a,*`; sekcja i ważność), `ZAPISZ a[,z]` (dzielenie na bloki po 1024 słowa; `z` = numer pierwszego bloku TM; koniec taśmy → `CHR = 1`, taśma bez zmian), `ZAMKNIJ (S|Z)`, `ZNAJDZ a : y[,s]` (od początku, 4 znaki nazwy), `POSUN`, `POBIERZ a[,n]` (suma długości bloków TM musi równać się rozmiarowi bloku), `ZMIEN` (komunikat `ZMIEN SZPULE NA 1 - 0a` na konsolę operatora, nie na wydruk programu [G 172–173]: trait `Output::console` (CLI: stderr), zawsze też `Interp::console_text()`, WASM: pole `console` wyniku; kolejność szpul 0 → 1 → … → N → 0; założenie następnej szpuli kompletu stacji cyklicznie, a stacja bez kompletu, czyli w pamięci, dostaje pustą; API rdzenia: `Interp::set_reels`/`reels`/`current_reel`), funkcje `CHR(n)` i `BTM(n)`. `CHR` zgodnie z G, głowica wg §2.6 dokumentu 09. Kody `XZ`/`XP`/`XC` z tabeli G 390 to błędy miękkie (`soft_errors`), numer stacji spoza 0–7 to `XT` (przyczyna 62). Błędy własne (bez opisu skutku w G): niezgodny rozmiar w `POBIERZ` (PO 7.7), `POSUN`/`POBIERZ a,n` poza taśmą (PO 7.9).
  - *Wstawki SAS*: pierwotnie tylko rozpoznanie składni i błąd translacji; whitelisty nie zrobiono, bo treść wstawek w G to kreski [G 179], a makrorozkazy biblioteczne (`SCT`, `ARS`, `EXP`, `LNX`, `PKS`…, 13 §4) mają w G tylko listy parametrów. Wykonanie wstawek użytkownika na emulowanym ZAM-41 (wariant (c) z 13 §8 pkt 1) jest zrobione jako etap 1 z §3.7; makrorozkazy elementarne (etap 3) są zrobione, funkcje S i pozostałe makra zostają poza zakresem.
  - Nowe PO: 7.11 (wiązanie stacji z kanałem i modułem), 7.12 (pojemność szpuli, 3,3 mln słów), 7.14 (niezgodny rozmiar `POBIERZ`), 7.15 (`OTWORZ a,*` na pustej taśmie lub bez MKZ: `CHR = 3`), 7.16 (`POSUN` poza taśmą), 13.11 (wykonanie wstawki poza emulacją). Numery do dopisania w `pytania-otwarte.md`.

### 8.3. Samodzielny plik wykonywalny

**Stan: zrobione (M6, część „plik wykonywalny”).** Wybrany wariant: dołączony ładunek (trailer), jak w QuickJS i `deno compile`. Binarka `sako` zawiera cały interpreter; `sako -z PLIK` kopiuje ją i dopisuje na końcu program z ustawieniami.

```
sako -z PLIK [-d PLIK] [-m PLIK] [-b N[:PLIK]] [-t S[:N]:PLIK]… [--limit S:N,K:N,C:N] [--klucze LISTA] [--postmortem] kod.sako
```

Nazwa opcji opisuje wynik (plik wykonywalny), nie mechanizm. Domyślnie (kompilacja, M9) `-z` buduje plik z obrazem pamięci ZAM-41 w ładunku (znacznik `SAKOEXE2`, niżej); z `--interpretuj` buduje plik z tekstem programu (`SAKOEXE1`). Zbudowany plik zachowuje się jak `sako kod.sako` i nie ma `--wersja` ani `--pomoc`. Osobnego podpolecenia nie ma, więc program o nazwie `bundle` nie wymaga `./bundle`.

- `-z PLIK` zamiast uruchamiać program buduje plik. Pozostałe opcje jak w §4.5; program jest sprawdzany parserem już przy tworzeniu. Plik wynikowy dostaje prawa 0755 na Uniksie.
- **Wbudowane ustawienia domyślne** (po scaleniu `sako.ini`/`-m` z opcjami, opcje wygrywają): program (tekst w `SAKOEXE1`, obraz w `SAKOEXE2`); dane z `-d` (**zawartość** pliku); `klucze` (tekst); `postmortem`; `limit` (tekst w składni `--limit`, np. `S:2,K:20k`; uszkodzony tekst to błąd uruchomienia, kod 2); bęben (**tekst `N[:PLIK]`**, czyli rozmiar i ścieżka, nie zawartość pliku bębna); taśmy (**lista `S:N:PLIK` albo `S:PLIK`** z `-t` i `tasma_a`…`tasma_h`: ścieżki i liczba szpul kompletu, nie zawartość). Pliki bębna i taśm są czytane i zapisywane przy każdym uruchomieniu, jak w zwykłym `sako`, a ścieżki względne liczą się od bieżącego katalogu.
- Plik czyta przy starcie swoją stopkę (`current_exe`, odczyt z końca). Jeśli ma znacznik, wykonuje osadzony program; jeśli nie, działa jak zwykłe `sako`. Uszkodzony ładunek (zła suma, długość, wersja) kończy się błędem, kod wyjścia 2.
- Ładunek jest doklejany do **czystej** binarki: gdy `-z` uruchomiono z pliku, który ma już ładunek, kopiowana jest tylko część przed nim, więc ładunki się nie dublują.
- Plik z ładunkiem **ignoruje argumenty wiersza poleceń** (także nieznane; kod wyjścia bez zmian): konfiguracja jest wbudowana przy tworzeniu. Docelowo `-z` może podawać listę przyjmowanych opcji. Kolejność źródeł danych: `DANE` w programie, dane osadzone, stdin.

Format (little-endian; kod w `crates/sako-cli/src/bundle.rs`): `[binarka][ładunek][stopka 24 B]`.
Stopka: `długość ładunku u64 | CRC32 ładunku u32 | wersja u32 (=1) | "SAKOEXE1"`.
Ładunek: `flagi u8` (bit 0 = są dane, bit 1 = POST MORTEM), potem pola `u32 długość + UTF-8`: program, dane (tylko przy bicie 0), klucze (jak `klucze=`), bęben (jak `-b`, pusty = brak), taśmy (wiersze `S:N:PLIK` albo `S:PLIK` jak `-t`, z liczbą szpul, pusty = brak). 

**`SAKOEXE2`** (`sako -z PLIK`, domyślnie; [kompilator.md](kompilator.md) §13): stopka `… | wersja u32 (=2) | "SAKOEXE2"`; ładunek ma flagę bit 4 (obraz zamiast programu) i na pierwszym polu zamiast tekstu programu obraz pamięci ZAM-41 (`Image::to_bytes`: kod, stałe, tablice, wejścia usług, opisy rozdziałów; bez listingu). Dane po `DANE` w programie są w obrazie; reszta pól (dane z `-d`, klucze, bęben, taśmy, czekanie, limit, POST MORTEM) jak w `SAKOEXE1`. Plik uruchamia obraz bez parsowania i analizy; znacznik i rodzaj ładunku muszą się zgadzać, inaczej plik jest uszkodzony (kod 2).

Odrzucony wariant B (`include_str!`/`build.rs`, program wkompilowany przy budowie): wymaga Rusta przy każdym programie i nie działa z przeglądarki. Minus wybranego wariantu: zmiana pliku po podpisaniu kodu (macOS/Windows) łamie podpis, więc podpisywać trzeba po `-z`.

---

## 9. Ryzyka i otwarte decyzje projektowe

| # | Ryzyko / decyzja | Skutek | Mitygacja |
|---|---|---|---|
| R1 | **Zaokrąglanie mantysy i wartości po nadmiarze nieznane** (PO 1.1, 1.2) | cyfry wydruków mogą się różnić w ostatniej pozycji od JL | konfigurowalne polityki + `--sweep policy` na korpusie (§7.2); najsilniejsze źródło dowodów to JL 106–135 |
| R2 | **Funkcje elementarne bez dostępu do biblioteki ZAM-41** (§3.3) | niezgodność ostatniej cyfry `SIN`, `LN`… | `funcs = correct` + tolerancja ±1; w razie znalezienia Części III — `funcs = klib` |
| R3 | **Konwersja binarno→dziesiętna przy `DRUKUJ` ≠ maszynowa** (PO 4.1, 07 §8.3 (b)) | różnice dla wartości w „połowie”, cyfr > 12 | zaokrąglenie 12-cyfrowe z P4.1; wariant (b) do emulatora |
| R4 | **Parser: kolizje nazwa/zwrot, brak słów zastrzeżonych, 4-znakowe nazwy** | błędne rozpoznanie zdań w rzadkich programach | strategia „najpierw zwrot z pełną składnią, potem przypisanie”; testy kolizji [11 §5]; tryb diagnostyczny pokazujący wybraną interpretację |
| R5 | **Gramatyka ZAM-41 nie jest zapisana w G** (PO 8.5) — wnioskowana z Dodatku D i W2 | nieznane konstrukcje | wersja parsera luźna, nieznane zdania → błąd „NIEZNANE ZDANIE” z kontekstem, nie „po cichu” |
| R6 | **Aliasowanie pamięci a tryb `safe`** | `safe` odrzuci przykłady G, które celowo łamią granice | domyślnie `compat`; `safe` tylko ostrzega w korpusie |
| R7 | **Kolejność przydziału zmiennych i adresów** (PO 5.4) | POST MORTEM i `ADR` nie zgodzą się z adresami z wydruków | adresy to P3; oznaczone jako nieporównywane w harnessie |
| R8 | **WASM: blokowanie, rozmiar, brak wątków** | zawieszanie karty, duży `.wasm` | `run(max_steps)` + `Yield`; `sako-num` w `alloc`; unikanie `std::fmt` floatów (i tak ich nie używamy) |
| R9 | **Środowisko: brak gotowego toolchainu Rusta** | nie da się zbudować ani testować | przed M1 przygotować środowisko z `cargo`, `wasm32-unknown-unknown`, `wasm-bindgen-cli`, `wasm-pack` |
| R10 | **Fałszywa pewność wydruków JL** (skośne skany, spacje) | testy ostre fałszywie czerwone/zielone | normalizacja spacji tylko dla JL; ścisłe testy tylko z G (`␣`) [tests/from-books/README.md] |
| R11 | **Wstawki SAS** w programach (SIN w G 356 itd.) | wstawki własne i ramka podprogramu działają (etapy 1–2); makra elementarne (etap 3) działają, pozostałe makrorozkazy biblioteczne nie | wykonanie na emulowanym ZAM-41 (§3.7); brakujące elementy to jawny błąd translacji lub „nieobsługiwane” |
| R12 | **ZAM-2** wymaga innego modelu liczb i dialektu parsera; brak przykładów w korpusie | duży koszt bez testów | dopiero po M5; wcześniej przygotować korpus W2 (przykłady W2, PDF 59–95) |
| R13 | **Rozmiar projektu a „oracle”**: jeśli interpreter ma być wzorcem, każda niepewność P1 to potencjalny falszywy wzorzec | błędne testy emulatora | wersjonowane polityki i etykieta w wydruku `--config-dump` (jakie decyzje P1 były aktywne) |

### Otwarte decyzje projektowe (do zatwierdzenia)

1. Reprezentacja programu: B (lista zdań + AST wyrażeń) — §2.4. **[propozycja]**
2. Czy parser rozstrzyga indeks/funkcję w parsowaniu (dwuprzejściowo), czy w analizie (§2.2). **[propozycja]**: analizator.
3. Domyślny tryb pamięci: `compat` w CLI; `safe` w playgroundzie dla edukacji? **[propozycja]** `compat` wszędzie, `safe` opcją.
4. Zaokrąglanie domyślne mantysy (nearest half-up) do czasu dowodów — **[propozycja]**, patrz §6.2.
5. Środowisko budowania z Rustem i narzędziami WASM (R9).
6. Format taśm: przyjęty własny (§4.5, nagłówek `SKTP`); zgodność z KO 117–122 odłożona. Pojemność bębna: 40 000 słów.
7. Czy czołówka ma być wymagana (`header = required`) w trybie ścisłym zgodności z korpusem JL: **[propozycja]** nie wymagana, rozpoznawana.
8. Strategia wersjonowania polityk P1 w trailerze pliku wykonywalnego i w wydruku (R13).
