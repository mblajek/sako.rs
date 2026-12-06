# 02. Leksyka: znaki, wiersze, zdania, etykiety, komentarze, kody

Rozdział opisuje to, co robi analizator leksykalny: z jakich znaków składa się program, które są istotne, jak dzieli się go na wiersze i zdania, jak wyglądają etykiety, komentarze i słowa kluczowe (zwroty), oraz jakimi kodami znaki są zapisane na nośnikach i w pamięci. Dialekty: **ZAM-41** (G, JL, SB, KO) i **ZAM-2** (C1, W2). M22 pominięto.

Główne źródła: G 15–21, 32–33, 42–43, 177 (opis języka), G 293–297 (Dodatek A, kod KW6), G 325–334 (Dodatki C i D); KO 63, 174–177 (KW-6 jeszcze raz, niezależnie); JL 66–72 (znaki i kody dalekopisu); SB 9; C1 13, 27–28, 38, 46; W2 111–112, 144–155, 187–199 (gramatyka).

Odsyłacze do innych rozdziałów: zapis liczb — [03](03-liczby-i-arytmetyka.md); znaki działań i priorytety — [04](04-wyrazenia.md); semantyka etykiet i `*` — [05](05-zdania.md); nazwy (4/3 znaki, zastrzeżenia) — [06](06-deklaracje-i-pamiec.md) §1; urządzenia i `CZYTAJ`/`DRUKUJ WIERSZ` — [07](07-wejscie-wyjscie.md).

---

## 1. Alfabet języka

### 1.1. ZAM-41: kod KW6 i klasy znaków

Translator ZAM-41 czyta program „w kodzie wewnętrznym sześciobitowym (KW6)” i w nim wyprowadza wyniki; inne kody przekodowuje system operacyjny SO-141 [G 15] `[pewne]`. Każdy znak jest dla translatora albo **istotny** (analizowany), albo **nieistotny** (pomijany), albo **niedozwolony** (błąd): „Znak istotny - podlega analizie; znak nieistotny - jest pomijany; znak niedozwolony - powoduje sygnalizację błędu” [G 17] `[pewne]`. Przynależność znaków do klas jest w Dodatku A, kolumna „I” [G 293–296]. Reguły nie obowiązują dla parametrów `TEKST` i `TABLICA` (p. §9 Wskazówki, „konteksty surowe”).

Klasy KW6 wg kolumny „I” [G 293–296] `[pewne]` (kody dziesiętne w nawiasach):

| Klasa | Znaki |
|---|---|
| **I** istotne | litery `A`–`Z` (21–46); cyfry `0`–`9` (48–57); `.` (2) `(` (3) `+` (4) `*` (5) `)` (6) `-` (8) `/` (9) `,` (10) `:` (11) `=` (13) `[` (14); LF = NL (58); `◊` (59) |
| **1** i **2** — „para znaków istotnych równoważnych” | `'` (12) i `?` (18) tworzą parę „1”; `]` (15) i `>` (17) parę „2” („2 – znaczenie jak dla 1”) [G 296] |
| **N** nieistotne (pomijane) | NUL (0), **SP** (1), `<` (16), ESC (19), SO (20), SI (47), FF (60), CS (61), CR (62), DEL (63) |
| **ND** niedozwolone | `;` (7) — „w zdaniach nie może występować” [G 296] |

Uwagi:

- Spacja jest nieistotna: „teksty: LINIA i L I N I A z punktu widzenia translatora są równoważne” [G 17] `[pewne]`.
- CR (62) jest nieistotny, więc plik z końcami wierszy `CR LF` jest dla translatora równoważny plikowi z samym `LF` `[wniosek]` z tablicy [G 295] i z [G 326 f)].
- `<` (kod 16) jest nieistotny, mimo że istnieje w KW6; G nazywa go w tabeli „(LF)” [G 293], a KO „LT” [KO 174]. Język ZAM-41 nie ma relacji „mniejsze” (tylko `>` i `=`, [G 329]) `[wniosek]` — dlatego znak ten nie jest w ogóle potrzebny.
- `;` jest niedozwolony w zdaniach SAKO, ale jest separatorem zdań w czołówce systemu (JOM) [G 226] — czołówka nie jest programem SAKO (§6.4).
- Znaku spoza 64 kodów KW6 w źródle po prostu nie ma; źródło w Unicode wymaga mapowania (§9).

### 1.2. ZAM-2: alfabet dalekopisowy

C1 definiuje znaki zdań SAKO jako dostępne na dalekopisie [C1 27–28] `[pewne]`:

1. alfabet łaciński, **26 liter** `A`–`Z`;
2. cyfry `0 1 2 3 4 5 6 7 8 9`;
3. znaki działań i relacji `+ - × / * = ≡ >`;
4. separatory i nawiasy `. , : ( )`;
5. spacje.

SB (ZAM-41, dalekopis M2) podaje „znaki pisarskie”: litery `A`–`Z`, cyfry, `+ - ◊ / * = ] . , : ( )`, spacja, linia, powrót [SB 9] `[pewne]`. JL dodaje do separatorów apostrof (`. , : ' ( )`) [JL 66] i mówi o „alfabecie łacińskim składającym się z 24 liter” oraz o „tylko dużych lub tylko małych literach w zależności od typu dalekopisu” [JL 66] — „24” jest oczywistą pomyłką druku wobec 26 w C1, SB i tablicy KW6 `[wniosek]`.

W2 w zdaniach używa liter polskich w druku (`CAŁKOWITE`, `ROZDZIAŁ`, `IDŹ DO ROZDZIAŁU`, `BĘBNA`, `POWTÓRZ`) obok zapisów bez ogonków (`CALKOWITE`, `ROZDZIAL`, `IDZ DO`, `BEBNA`, `POWTORZ`); obie postacie występują w tej samej książce (liczność w W2: `CAŁKOWITE` 13, `CALKOWITE` 12; `ROZDZIAŁ` 53, `ROZDZIAL` 17). Alfabet dalekopisu ma tylko 26 liter łacińskich [C1 13, 27], więc ogonki są cechą druku, a nie języka `[wniosek]`. W ZAM-41 zwroty są drukowane wyłącznie bez ogonków („BEBEN”, „POWTORZ”, „SKOCZ”) [G 1–50; G 328–334] `[pewne]`.

### 1.3. Małe litery i litery polskie

- **Małe litery:** KW6 ich nie zawiera (kody 21–46 to tylko wielkie) [G 293–294]. Przykłady w JL mają czołówki pisane małymi literami (`tytul:wydruk tasmy 5-kanalowej…`, [JL 58]), co zgadza się z uwagą JL o dalekopisach „tylko z małymi literami” — czyli to kwestia klawiatury, a nie osobnych kodów `[wniosek]`. Interpreter może składać małe litery do wielkich jako rozszerzenie; źródła tego nie opisują.
- **Litery polskie:** nie ma ich w KW6 ani w kodach dalekopisu. Są tylko **na wyjściu**: dekodery drukarki `DDW2`/`DDW2B` (a częściowo `DDW1`) drukują sekwencję „litera + `◊`” jako jedną polską literę: `A◊`→Ą, `C◊`→Ć, `E◊`→Ę, `L◊`→Ł, `N◊`→Ń, `O◊`→Ó, `S◊`→Ś, `Z◊`→Ź (w DW1 tylko Ą, Ę, Ł, Ż; tam `Z◊` = Ż, w DW2 = Ź) [G 295, 297] `[pewne]`. Dotyczy tekstów wypisywanych (np. `TEKST`), a nie identyfikatorów.

### 1.4. Glify w drukach: tabela odpowiedników

Druki używają różnych glifów dla tych samych znaków, bo źródła powstały przy różnych kodach dalekopisu (M-2 międzynarodowy i Ferranti). JL tłumaczy to wprost [JL 66–67, 71–72]. Z Dodatku A [G 293–295] i JL wynika:

| Pojęcie | KW6 (kod) | Druk G / SB (M-2) | Druk JL / C1 / W2 (Ferranti) | Uwagi |
|---|---|---|---|---|
| mnożenie | `◊` N6 (59) | `◊` [G 48; SB 9] | `x` [JL 66, 82; W2 109], `×` [C1 27] | z Ferrantiego `×` dekodowane do kodu 59 [G 295] |
| potęgowanie | `*` AS (5) | `*` | `✱` (JL) / `*` | zaciemniona gwiazdka w druku JL [JL 66] |
| „większe” | `]` RB (15) i `>` GT (17) (para „2”) | `]` [SB 9; JL 67] i `>` [G 329] | `>` [JL 71; C1 28] | JL: „Znak > w kodzie Ferrantiego = znak ] w kodzie M2” [JL 71] `[pewne]` |
| równoważność (przypisanie logiczne) | `[` LB (14) | `[` [G 328] | `≡` [JL 67, 72; C1 28; W2 187–199] | JL: „[ znak równoważności w kodzie M-2”, „≡ … w kodzie Ferrantiego” [JL 67] `[pewne]` |
| „staje się”/równość | `=` EQ (13) | `=` | `=` | bez wariantów |
| nowa linia | LF (58) | NL / LF | `P.K.` + `LINIA` = `(KL)` w W2 | p. §2 |
| separatory | `. , : ( )` | te same | te same; w JL dodatkowo `'` | `'` (12) w KW6 to AP |

Dodatkowa pułapka w Ferrantim: strzałka `→` (kod 20) jest dekodowana na `;` (KW6 7), czyli znak niedozwolony w zdaniach [G 293: FERRANTI DFE6 WE przy `;`] `[jedno źródło]`.

**Romb `◇`** w G (cztery miejsca) to wariant druku `◊` [wniosek, szczegóły w [04](04-wyrazenia.md) §1.2].

---

## 2. Wiersz

**ZAM-41.** Wiersz to ciąg znaków bez wewnętrznego NL, zakończony NL; pojedynczy NL też jest wierszem. „Wiersz programu nie może zawierać więcej niż **120 znaków istotnych** (ilość znaków nieistotnych jest dowolna)” [G 17] `[pewne]`. Przekroczenie to błąd translatora nr 1: „Wiersz pobrany przez translator zawiera więcej niż 120 znaków” [G 378] — w komunikacie nie ma słowa „istotnych”, więc nie wiadomo, czy translator liczy spacje (§11).

**Wiersz pusty** zawiera same znaki nieistotne poza NL; jest pomijany i nie liczy się przy sygnalizacji błędów [G 17; G 234 dla czołówki translatora] `[pewne]`. Wyjątek: wiersz pusty będący parametrem `TEKST`, `TEKST WIERSZY` nie jest pomijany [G 123–124; p. §3 w [07](07-wejscie-wyjscie.md)].

**Koniec wiersza:** ZAM-41 — LF (kod 58, „NL”); ZAM-2 — CR; różnica „jest istotna tylko przy liczeniu wierszy będących parametrami tekstowymi zdań TEKST i TEKST WIERSZY” [G 326 f)] `[pewne]`. W gramatyce W2 koniec wiersza to symbol `(KL)` = „karetka, linia”, czyli dwa znaki dalekopisu: `P.K.` (powrót karetki, kod 30) i `LINIA` (kod 13) [W2 187] `[pewne]`.

**Długość w ZAM-2.** Źródła ZAM-2 nie podają limitu długości wiersza źródłowego (nie znaleziono, także w C1 27–28). Liczba **69 znaków** dotyczy wiersza *wydruku*: dane z `DRUKUJ`, `TEKST`, `SPACJA` nie mogą jej przekroczyć [W2 147–152; patrz [07](07-wejscie-wyjscie.md) §1.3] `[pewne]`. Nie myli się jej z długością wiersza programu.

**Sprzeczność co do limitu w ZAM-41:** G (nr błędu 1) i opis wiersza podają **120** [G 17, 378], SB (błąd nr 1) podaje „więcej niż **128** znaków” [SB 96] `[sprzeczność]`. SB opisuje starszą (1971) wersję translatora; G to wersja końcowa (1972). Przyjmować 120 dla ZAM-41 `[wniosek]`.

**Przeniesienie zdania do następnego wiersza (kontynuacja listy).** Zdania, których „listy parametrów mogą być przenoszone” (grupa b), kontynuuje się tak: „Translator traktuje następny wiersz programu jako dalszy ciąg zdania poprzedniego, jeżeli trzy znaki: `,-` i nowa linia (NL) kończą poprzedni wiersz. Brak w/w ciągu oznacza, że przeniesienia nie będzie” [G 19] `[pewne]`. Przykłady [G 65, 89, 112, 136]:

```
CALKOWITE : A1,A2,A3, -
            B1,K,L, -
            Z
SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1,2A7,-
                   NASTEPNY, 1A
DRUKUJ (4) : 5,17,-241,-
             4321,100
```

Ponieważ spacje są nieistotne, `, -` ze spacją też działa `[wniosek]`. Przeniesienie można stosować wielokrotnie [C1 46]. Łączenie dotyczy tylko list (nie wszystkie zdania na to pozwalają — to w opisie każdego zdania). Zdania klasy 5 (`TABLICA`, `TEKST`, `TEKST WIERSZY`) zajmują „z założenia” więcej niż jeden wiersz i mają własne reguły [G 19].

**ZAM-2:** ten sam mechanizm, ale znakiem przeniesienia jest `-` po przecinku na końcu wiersza: „Stosuje się w tym celu znak `-`, który stawia się po przecinku, oddzielającym ostatni symbol w górnym wierszu od pierwszego symbolu w wierszu poniżej” [C1 46; W2 111–112], przykład `WE, RTZ, UI, OP, ASDF, -` / `GHJK, KL, YXC`. JL (ZAM-41): „przeniesiona do następnego przez znak ,—” [JL 69] `[pewne]`. Gramatyka W2 zapisuje to jako `⟦[ - (KL)]<nazwa>⟧` [W2 190] — separator listy `,` z opcjonalnym `-` i końcem wiersza.

---

## 3. Zdanie

- „Każde zdanie języka SAKO musi zajmować całkowitą ilość wierszy” [G 19] `[pewne]`: w jednym wierszu nie ma dwóch zdań. C1: „Każde wyrażenie [tu: zdanie] rozpoczyna się od nowego wiersza. Ilość wierszy zajętych przez zdanie wynika wyłącznie z jego budowy. Naogół zdania SAKO zamykają się w jednym wierszu” [C1 28] `[pewne]`. Jedyna rzecz, jaka może stać w wierszu przed zdaniem, to etykiety (§4).
- **Zakończenie zdania** jest implicite: koniec wiersza (albo, dla zdań z listami, wiersz bez `,-`). Nie ma znaku końca zdania; `;` jest niedozwolony. W ZAM-2 gramatyka mówi to wprost: zdanie = `[numer] {deklaracja | rozkaz | zdanie powtórz | komentarz} (KL)` [W2 189] `[pewne]`.
- **Klasy zdań wg G** [G 18]: (1) deklaracje, (2) przypisujące, (3) sterujące, (4) współpracy z pamięciami pomocniczymi, (5) tablice i teksty, (6) struktura, (7) opisujące podprogramy, (8) opisujące rozdziały, (9) wstawki (SAS, taśma), (10) komentarze. Trzy grupy wg liczby wierszy: (a) jeden wiersz, (b) listy do przenoszenia, (c) z założenia wielowierszowe (klasa 5). Wg działania: wykonujące się, opisujące, oba naraz [G 19].
- Pełny spis składni zdań: G 328–334 (Dodatek D); tabela zwrotów w §6.
- **Koniec programu:** ostatnim zdaniem jest `KONIEC` [G 19]; w ZAM-2 `KONIEC [: n]` [W2 189] (szczegóły [05](05-zdania.md) §10).

---

## 4. Etykiety

**Postać** (ZAM-41): „ciąg liter i cyfr zaczynający się **od cyfry**. Ciąg powinien zawierać przynajmniej jeden znak. Maksymalna długość etykiety zależy tylko od długości wiersza”; identyfikujące są tylko pierwsze cztery znaki [G 42] `[pewne]`. Spacja jest nieistotna: `1 ALA` ≡ `1ALA`, `1ALARM` ≡ `1ALA`. Poprawne: `1`, `1A`, `1ALARM`, `1 ALA`; błędne: `1.` (kropka), `A12` (zaczyna się od litery) [G 43] `[pewne]`.

**ZAM-2** (tu etykieta nazywa się „numer”): „ciąg liter, cyfr i spacji, rozpoczynający się od cyfry”, identyfikują cztery pierwsze znaki nie licząc spacji [C1 38; W2 102–103]; przykłady `1`, `1 WYJSCIE`, `2BC`, `789`, `3XG5`. Gramatyka: `<numer,55> ::= <cyfra> | <numer>{<litera>|<cyfra>}` [W2 197] `[pewne]`. Zgodne z ZAM-41 (spacje nieistotne).

**Zapis w wierszu** [G 42–43] `[pewne]`:

- po każdej etykiecie musi stać nawias zamykający `)`, niezależnie od tego, czy etykieta jest w osobnym wierszu, czy w wierszu zdania;
- etykieta w wierszu zdania stoi z jego **lewej** strony; kilka etykiet przed zdaniem dotyczy tego samego zdania;
- etykieta przed zdaniem, które nie tworzy rozkazów (np. `CALKOWITE`), dotyczy najbliższego następnego zdania generującego rozkazy;
- etykiety są **niedozwolone** przed `ROZDZIAL` i `JEZYK SAS`;
- można pisać etykiety, do których nikt się nie odwołuje.

ZAM-2: numer z lewej strony rozkazu, oddzielony nawiasem zamykającym; dwa rozkazy mogą mieć ten sam numer tylko poza wspólnym podprogramem lub rozdziałem [C1 38] (rozstrzygnięcie zakresu ważności — [05](05-zdania.md) §1.3).

**Gwiazdki przed etykietą (składnia).** W `POWTORZ` wskaźnik zasięgu stawia się jako `*` przed etykietą lub po niej (`*4)`, `1A)*`, `**)`): np. `* * 1A)` ≡ `1A)* *` ≡ `1A)*)*)` [G 91] (wg [05](05-zdania.md) §1.3). W ZAM-2 gwiazdkę stawia się „z lewej strony numeru α” (`* 6)`), a przy zdaniu bez numeru samo `*)` [W2 127–128]. Dla leksera: w prefiksie wiersza mogą występować: `*`, cyfra, znaki alfanumeryczne i `)`; wzorzec prefiksu to `{ '*' | etykieta ')' }*`. Znaczenie (liczba gwiazdek = głębokość zagnieżdżenia) — [05](05-zdania.md) §6.2. Reguła z błędów translatora: zdanie `POWTORZ`, dla którego nie wystąpiła gwiazdka, to błąd nr 10 [G 378].

**`NASTEPNY`** (bez `Y`→`EGO`): słowo, które „ma własność etykiety” w zdaniach sterujących i zastępuje etykietę zdania napisanego bezpośrednio po zdaniu sterującym [G 42] `[pewne]`. Przykłady: `STOP NASTEPNY`, `GDY A > B : 1A, INACZEJ NASTEPNY`, `SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1, 2A7, NASTEPNY, 1A` [G 89, 90]. W gramatyce ZAM-2 spotyka się też „NASTEPNEGO” w `SKOCZ DO … NASTEPNEGO` [W2 191] — chodzi o tę samą rolę.

---

## 5. Komentarze

**ZAM-41 [G 177]** (`KOMENTARZE`): „W języku SAKO przewiduje się dwa typy komentarzy tj. wiersze zaczynające się od dwukropka lub od dwóch znaków: `K)`. Są to zdania, które w całości pomija translator a mogą służyć jako objaśnienia programu lub też jako parametry dla programu SMAD” (informacja do magazynowania tekstu na taśmie bibliotecznej). Postać: `K) dowolny ciąg znaków zawarty w jednym wierszu` albo `: dowolny ciąg znaków zawarty w jednym wierszu` `[pewne]`. Przykłady G:

```
K) TO JEST KOMENTARZ POMIJANY PRZEZ
K) TRANSLATOR
:  TO TEŻ JEST KOMENTARZ
: :   - WSTAWKA -
```

(ostatni wiersz i `:: - ALA -` na taśmie bibliotecznej [G 175–176] to komentarze będące parametrami dla SMAD.) Komentarz to więc **cały wiersz**; zajmuje jeden wiersz (wielowierszowy komentarz to kilka komentarzy `K)`). JL: tekst komentarza „musi rozpoczynać się od symbolu `K)` lub `:` a wówczas jest przez maszynę ignorowany do najbliższego znaku kareta + linia”, może stać „w dowolnym miejscu programu pomiędzy rozkazami” [JL 97–98] `[pewne]`. W komentarzu mogą występować znaki w ogóle niedozwolone (np. polskie litery w przykładzie G: „TEŻ”) — tekst pomija się bez klasyfikacji znaków `[wniosek]`.

**ZAM-2.** C1: komentarze „mają jedynie charakter objaśnień … i są pomijane zarówno przy wprowadzaniu jak i przy wykonywaniu programu” [C1 27]. W2: „Komentarz może składać się z kilku wierszy. Każdy wiersz komentarza stanowi ciąg dowolnych znaków dalekopisowych, którego pierwszym znakiem jest litera **K**, zaopatrzona z prawej strony w nawias zamykający” [W2 155]; przykłady `K) PIERWIASTEK JEST UJEMNY`, `K) BADANIE, CZY WARUNEK ZBIEŻ-` / `K)     NOŚCI JEST SPEŁNIONY` [W2 154] `[pewne]`. Gramatyka: `26. <komentarz> ::= K) <tekst,51>`, `<tekst> ::= ciąg znaków nie zawierający (KL)` [W2 194, 197]. Dwukropkowej formy komentarza w ZAM-2 nie ma (jest w ZAM-41 i w czołówkach).

**Gdzie mogą stać.** Komentarz jest zdaniem (klasa 10 [G 18]; alternatywa `komentarz` w def. 5 W2 [W2 189]), więc stoi między zdaniami, a nie wewnątrz zdania ani między wierszami kontynuowanej listy `[wniosek]`. Nie mylić z etykietą: etykieta zaczyna się od cyfry, więc `K)` na początku wiersza nie jest etykietą. Dwukropek w początku wiersza oznacza komentarz; wewnątrz zdania `:` jest separatorem zwrotu od parametrów (`LINIA : 5`).

**Inne „komentarze” (nie mylić):**

- *komentarze w danych liczbowych* (`TABLICA`, `TABLICA OKTALNA`, dane `CZYTAJ`): „Komentarz zaczyna się od dowolnej litery, może zawierać dowolny ciąg znaków nie zawierający znaków: `=`, `:`, NL. Dowolny z powyższych znaków (`=`, `:`, NL) kończy komentarz” [G 73; dla `CZYTAJ` G 130] `[pewne]`. Przykład G 74: w danych tablicy komentarzami są `A (1,0) =`, `A (1,1) :`, `A (1,2) =`, a „1  TO JEST TABLICA CALKOWITA” daje liczbę 1; w danych `CZYTAJ`: `DANE PROGRAMU:   to jest komentarz` [G 130]. W2: „Komentarz musi zaczynać się od litery, a kończyć na znaku `=` lub `:`… Komentarz może zajmować część, cały, a nawet kilka wierszy formularza” [W2 144–145], a w gramatyce `<komentarz wejść,47> ::= <litera> <ciąg znaków nie zawierający znaku : ani -> {: | -}` [W2 197]. `[sprzeczność]` drobna: proza W2 mówi `=` lub `:`, gramatyka `:` lub `-` (druk rozmyty, `-` może być zniekształconym `=`) oraz G: dodatkowo NL kończy komentarz, W2: komentarz może zajmować kilka wierszy. Szczegóły danych — [07](07-wejscie-wyjscie.md) §4.2.
- *komentarz w czołówkach* (JOM i translatora): wiersz zaczynający się od `:` kończy się na LF [G 226, 234].
- *komentarze `/* */` i od `:` we wstawkach SAS* [G 339–340] — rozdział o SAS.
- *zdania pomijane „jak komentarz”* w ZAM-41: stare zdania skali (`SKALA DZIESIETNA PARAMETROW`, `USTAW SKALE …`, `ZWIEKSZ SKALE … 0`) i `KONIEC ROZDZIALU` są rozpoznawane i pomijane [G 326–327].

---

## 6. Słowa kluczowe i zwroty

### 6.1. Definicja i pisownia

„Zwrot — jest to ściśle określony ciąg liter, który określa typ zdania i pozwala je wyróżnić spośród innych. Zwrot, jeżeli zdanie go posiada, występuje zawsze na początku” [G 21] `[pewne]`. Nie każde zdanie ma zwrot: przypisanie (`A = B`, `A [ B`, `F( ) = B`, `(*A,B) = F(…)`) nie ma [G 328]. ZAM-2: „Pewne określone ciągi znaków (nie licząc spacji) nazywać będziemy zwrotami języka SAKO” (`CZYTAJ:`, `NASTEPNY`, `GDY`) [C1 28].

- **Spacje wewnątrz zwrotu są nieistotne:** `SKOCZDO` ≡ `SKOCZ DO` [G 21] `[pewne]`.
- **Pisownia bez polskich znaków** w ZAM-41 (`POWTORZ`, `BEBEN`, `SKOCZ WEDLUG`, `IDZ DO ROZDZIALU`) [G 328–334] `[pewne]`.
- **Warianty tego samego zwrotu** [G 16, 118, 120]: `LINIA`/`LINII`, `SPACJA`/`SPACJI` — „Zwroty SPACJA i SPACJI są równoważne” [G 118; LINIA/LINII G 120]; w opisie `{ LINIA 5 / LINIA : 5 / LINII 5 }` [G 16]. Dwukropek po zwrocie jest często „nieistotny” (oznaczany `[:]` w Dodatku D, np. `SKOCZ DO [:] 1E`).
- **Zwroty nie są słowami zastrzeżonymi** [G 32] `[pewne]`: zmienna może się nazywać jak zwrot, o rodzaju zdania decyduje składnia (por. [06](06-deklaracje-i-pamiec.md) §1.5). Do zastrzeżonych należą tylko nazwy funkcji języka (SB 25: m.in. SUM, ILN, DOL, ODL, SEL, MAX, ASN).
- **Skróty:** w zdaniach programu SAKO źródła nie podają skracania zwrotów do kilku liter. Reguła „identyfikujące są pierwsze cztery litery zwrotu, pozostałe pomijane” dotyczy tylko **czołówki translatora** [G 234] (i JOM). Dla zdań SAKO nie ma takiej reguły — interpreter ma rozpoznawać pełne zwroty `[wniosek]`.
- `POWTORZ OD e1`: zwrot `OD e1` jest pomijalny [G 90].

### 6.2. Tabela zwrotów ZAM-41 (G Dodatek D, PDF 328–334)

Pełna składnia każdego zdania jest w G 328–334 i w rozdziałach 04–08. Zwroty (druk G, bez skrótów):

| Klasa | Zwroty |
|---|---|
| przypisujące | (brak zwrotu) `A = B`, `A [ B`, `A(=I,…,=N)= B`, `F( )= B`, `F( )[ B`, `(*A,B,…) = F(…)`; `PODSTAW` [G 328–329] |
| sterujące | `SKOCZ DO`, `SKOCZ WEDLUG`, `POWTORZ [OD]`, `GDY` (z `INACZEJ`; `GDY A>B`, `GDY A=B`, `GDY BYL NADMIAR`, `GDY KLUCZ`), `STOP`, `WROC` [G 329] |
| deklaracje | `CALKOWITE`, `BLOK` [G 330] |
| pamięci pomocnicze | `PISZ NA BEBEN OD`, `CZYTAJ Z BEBNA OD`, `OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN` [G 330–331] |
| tablice, teksty | `TABLICA`, `TABLICA OKTALNA`, `TEKST`, `TEKST WIERSZY` [G 331–332] |
| struktura | `STRUKTURA` [G 332] |
| podprogramy | `PODPROGRAM` [G 332] |
| rozdziały | `ROZDZIAL`, `KONIEC`, `IDZ DO ROZDZIALU` [G 333] |
| wstawki | `JEZYK SAS` (kończy `JEZYK SAKO`), `BIBLIOTEKA`, `PRZESTAW` [G 333] |
| komentarze | `K)`, `:` [G 333] |
| wejście-wyjście | `CZYTAJ`, `DRUKUJ`, `CZYTAJ WIERSZ`, `DRUKUJ WIERSZ`, `CZYTAJ OKTALNIE`, `DRUKUJ OKTALNIE`, `SPACJA`, `LINIA`, `STRONA` [G 333–334] |

Słowa pomocnicze, które nie są zwrotami zdań, ale leksykalnie są słowami kluczowymi: `NASTEPNY`, `INACZEJ`, `BYL NADMIAR`, `KLUCZ`, `OD`, `NIWELUJ NADMIARY` (czołówka) oraz nazwy funkcji języka (Dodatek B, [04](04-wyrazenia.md) §4.1).

### 6.3. ZAM-2: różnice w zbiorze zwrotów

ZAM-2 ma zdania, których ZAM-41 nie ma lub ignoruje: `SKALA DZIESIETNA/BINARNA PARAMETROW`, `USTAW SKALE DZIESIETNIE/BINARNIE`, `ZWIEKSZ SKALE …`, `KONIEC ROZDZIALU` (ZAM-41 je pomija, [G 326–327]); ZAM-41 dodaje zdania taśm magnetycznych oraz `BIBLIOTEKA`, `PRZESTAW` [G 325]; `CZYTAJ WIERSZ` i `DRUKUJ WIERSZ` istnieją już w ZAM-2 [W2 145–148]. W2 pisze `NASTEPNY`, `POWTÓRZ`, `IDŹ DO ROZDZIAŁU` z ogonkami lub bez (p. §1.2).

### 6.4. Czołówki (poza programem SAKO)

Czołówka systemu (język JOM) i czołówka translatora poprzedzają program. Reguły leksykalne są inne: zdania czołówki systemu oddziela `;` (LF nie kończy zdania), kropka kończy czołówkę [G 226]; czołówka translatora jest budowana „podobnie” do SAKO: zdanie od nowego wiersza, zwrot od parametrów dwukropkiem, parametry po przecinkach, kontynuacja `,-`, komentarz od `:`, w zwrotach znaczą pierwsze cztery litery [G 234]. Szczegóły — rozdział 10 (planowany).

---

## 7. Kody znaków

### 7.1. KW6 (ZAM-41, 64 kody)

Struktura [KO 174; G 293–295] `[pewne]` (zgodność dwóch źródeł):

- kod = 6 bitów, `kod = 16·k + w`, gdzie `k` = 0..3 (bity x1x2), `w` = 0..15;
- `k=0` (0–15): `NU SP . ( + * ) ; - / , : ' = [ ]`;
- `k=1` (16–31): `< > ? ESC SO` (16–20), potem `A`–`K` (21–31);
- `k=2` (32–47): `L`–`Z` (32–46), `SI` (47);
- `k=3` (48–63): cyfry `0`–`9` (48–57), `LF` (58), `◊` (59), `FF` (60), `CS` (61), `CR` (62), `DE` (63).
- w słowie 24-bitowym mieści się tekst po 4 znaki KW6 (pola 0–5, 6–11, 12–17, 18–23) [KO 63]; w stałych tekstowych wstawek SAS: „do 4 kodów KW6 w słowie” [G 342–343].

Wartości potrzebne do `CZYTAJ WIERSZ` / `DRUKUJ WIERSZ` i analizy tekstów [G 293–295, KO 176–177] `[pewne]`:

| Znak | Kod | Znak | Kod | Znak | Kod |
|---|---|---|---|---|---|
| SP | 1 | `A` | 21 | `0` | 48 |
| `.` | 2 | `B`…`Z` | 22…46 | `1`…`9` | 49…57 |
| `(` | 3 | `+` | 4 | LF (NL) | 58 |
| `*` | 5 | `)` | 6 | `◊` | 59 |
| `;` | 7 | `-` | 8 | FF | 60 |
| `/` | 9 | `,` | 10 | CR | 62 |
| `:` | 11 | `'` | 12 | `=` | 13 |
| `[` | 14 | `]` | 15 | `>` | 17 |

Wzory: litera: `kod = (numer litery od A=1) + 20`; cyfra: `kod = 48 + wartość` (cyfry mają kody równe ASCII). Przykład ZAM-2 `GDY W(I)=51` testuje znak kodem dalekopisowym — to ZAM-2, kody inne (§7.3).

KW-8 (8-bitowy, osobny kod do tekstów) opisuje KO 175–177 (tablica 6.3 i wartości); translator SAKO go nie używa — pomijam (SP=64, `A`=130, `0`=96, LF=20 itd.) [KO 176–177].

### 7.2. Kody zewnętrzne: układ tablicy Dodatku A (G 293–295)

Tablica ma 64 wiersze (po jednym na kod KW6) i kolumny [G 293, 296]:

| Grupa kolumn | Znaczenie |
|---|---|
| **N, W, I** | KW6: znak z nazwą dwuliterową, kod dziesiętny, klasa istotności (§1.1) |
| **M-2**: `DM2C WE`, `W`, `S`, `DM2P WY` | dalekopis w kodzie międzynarodowym M2: znak zewnętrzny odczytany z taśmy → KW6 (WE, dekoder `DM2C`), wartość kodu `W` i „strona” `S`, oraz KW6 → M-2 (WY, dekoder `DM2P`) |
| **FERRANTI**: `DFE6 WE`, `W`, `S`, `D6FE WY` | to samo dla kodu Ferrantiego (dekodery `DFE6`, `D6FE`) |
| **DW1, DW2, DW2B** | jak wypisze znak KW6 drukarka wierszowa z dekoderem `DDW1`/`DDW2`/`DDW2B` |

`S` oznacza „stronę litery lub cyfry”: `L` (litery), `C` (cyfry), `L/C` oba; kod 5-bitowy ma dwa znaczenia zależnie od ostatnio nadanego znaku przełączenia rejestru [G 296; C1 14] `[pewne]`. Kolumna `W` to wartość kodu zewnętrznego w zakresie 0–31. Tablica pomocnicza [G 295] zawiera polskie litery (§1.3).

Znaczenie `W` — **ustalenie (wniosek, sprawdzone obliczeniem):** liczby w kolumnie `W` Dodatku A nie są numerami wierszy z tablic dalekopisu (JL 68, C1 13), lecz tymi numerami z **odwróconą kolejnością pięciu bitów** (kanał 1 jako najstarszy). Sprawdzono wszystkie 26 liter M-2 (JL 68, kolejność ITA2: E=1, LF=2, A=3, SP=4, …) i 26 liter Ferrantiego (C1 13 / JL 68: A=1 … Z=26): wszystkie zgadzają się z `rev5(kod)` poza `Y` Ferrantiego (poniżej); cyfry sprawdzone ręcznie (np. Ferranti `0`: kod 16 → `W`=1; M-2 `9`: kod 24 → `W`=3). `[wniosek]`

### 7.3. Dalekopis ZAM-2 (C1 Tablica 1)

Taśma pięciokanałowa (2⁵ = 32 kombinacje), każda kombinacja to jedna litera i jedna cyfra, a o tym, co jest wybrane, decyduje ostatnio zapisany znak przełączający „litera”/„cyfra” [C1 12–14] `[pewne]`. Tablica 1 [C1 13] (wartości dziesiętne kodu):

- `0` = przełączenie na **cyfry**; `27` = przełączenie na **litery**; `31` = `*/BŁĄD/` (anulowanie);
- litery: `A`=1, `B`=2, … `Z`=26 (kod = numer litery), z `P.K.` = 30 i `LINIA` = 13 po stronie cyfr; w wierszach 28–30 po stronie liter znaki niepewne (28 `-`?, 29 `?`, 30 nieczytelny);
- cyfry **nie** leżą pod kodami równymi wartości: `1`=1, `2`=2, `4`=4, `7`=7, `8`=8, `5`=21, `6`=22, `0`=16, `9`=25, `3`=19 (z JL 68), znaki: `(`=5, `)`=6, `LINIA`=13, `SP`=14, `,`=15, `>`=17, `:`=18, `/`=23, `x`=24, `+`=26, `.`=28, `P.K.`=30 (z C1 13 i JL 68; glify w C1 częściowo nieczytelne) `[pewne]` w układzie, `[jedno źródło]` dla pojedynczych glifów 3, 9–12, 19, 29.

Tablica 1 jest **kodem Ferrantiego**: układ tablicy JL 68 („KOD FERRANTIEGO … LP 0–31”) jest identyczny z C1 13, a G 326 b) mówi, że dane programu ZAM-2 były czytane „w kodzie FERRANTI” `[pewne]`. Kod M-2 to inny układ (międzynarodowy ITA2): E=1, LF=2, A=3, SP=4, S=5, I=6, U=7, CR=8, D=9, R=10, J=11, N=12, F=13, C=14, K=15, T=16, Z=17, L=18, W=19, H=20, Y=21, P=22, Q=23, O=24, B=25, G=26, 27 = przełączenie na cyfry, 28 M, 29 X, 30 V, 31 = litery [JL 68].

W słowie maszyny ZAM-2 znaki bywają zapisywane jako 6 bitów (5 bitów kodu + jedynka na „dwunastej pozycji” oznaczająca litery) przy `CZYTAJ WIERSZ`: znaki poprzedzone symbolem „Litery” dostają dodatkową jedynkę, a wartość znaku to jego kod z Tablicy 1 [W2 145–146] `[pewne]` (szczegóły — [07](07-wejscie-wyjscie.md) §1.4).

### 7.4. Wątpliwe miejsca tablicy (wiersze 12, 61 i Ferranti W=13)

W G cztery miejsca odczytu są niepewne [G 283–345]. Po zestawieniu z JL 68, KO 174 i regułą `rev5` (§7.2):

| Miejsce | Problem | Rozstrzygnięcie |
|---|---|---|
| **wiersz 12** (`'` AP) | glif w kolumnach M-2 (`'`) i DW2 `[?]`; Ferranti „η”; DW1 „Ł” | M-2 `W`=20 → kod 5 po stronie cyfr = „ʒ (APOSTROF)” [JL 68] oraz KW6 12 = AP [KO 174]: glif to **apostrof** `[wniosek, 2 źródła]`. Ferranti `W`=23 → kod 29 po stronie cyfr = „η” [JL 68]; po stronie liter ten sam kod 29 to `?` — dlatego `'` i `?` (wiersze 12 i 18) to w Ferrantim ta sama kombinacja w dwóch rejestrach, co tłumaczy klasę „1” (para równoważna) `[wniosek]` |
| **wiersz 61** (CS) | glif „≯”, DW2 „sl”, DFE6/D6FE niejasne | Ferranti `W`=15, `S`=L → kod 30 po stronie liter (glif w JL 68 „€”/„ɛ” z kreską); po stronie cyfr ten sam kod to CR (`W`=15, `S`=C). M-2 `W`=18, `S`=C → kod 9 po stronie cyfr (w JL 68 krzyżyk ozdobny). KO 174 rysuje CS jako „¤”. Funkcja CS to znak nieistotny (klasa N); glif DW2 pozostaje `[?]` |
| **Ferranti `W`=13 dla `V` (42) i `Y` (45)** | dwa różne znaki z tą samą wartością | `V`: kod 22 → `rev5`=13 (zgodne). `Y`: kod 25 → `rev5`=**19**; w G ta sama liczba 19 stoi przy cyfrze `9`, która dzieli kod 25 z `Y`, więc `W`=13 przy `Y` to **błąd druku w G** `[wniosek]` (jedyna niezgodność w 52 sprawdzonych literach) |

Dodatkowo: w G nazwa znaku wiersza 16 `<` ma w druku „(LF)” (powtórzenie nazwy LF z wiersza 58), a KO podaje „LT” [KO 174] `[wniosek]` — literówka G.

---

## 8. Różnice ZAM-2 ↔ ZAM-41 dotyczące znaków i zapisu

Zestawienie punktów z G, Dodatek C [G 325–327] i porównanych źródeł (pozostałe różnice, m.in. liczbowe, w rozdz. 03, 05, 06, 12).

| Zagadnienie | ZAM-2 | ZAM-41 | Źródło |
|---|---|---|---|
| kod danych programu | Ferranti (5 bitów, rejestry) | KW6 (6 bitów); inne kody przekodowuje SO-141 | G 326 b); G 15 |
| koniec wiersza | CR (`(KL)` = P.K. + LINIA) | LF (NL); CR nieistotny | G 326 f); W2 187 |
| komentarz | `K)` (cały wiersz) | `K)` lub `:` (cały wiersz) | W2 155; G 177 |
| przeniesienie listy | `-` po przecinku | `,-` i NL (ten sam zapis) | C1 46; G 19 |
| etykieta | „numer”: cyfra + litery/cyfry/spacje, 4 znaki | cyfra + litery/cyfry, 4 znaki, spacje pomijane | C1 38; G 42 |
| alfabet | 26 liter, `+ - × / * = ≡ >` | KW6: 64 znaki, `◊` mnoży, `[`, `]` | C1 27–28; G 293 |
| znaki niedozwolone | — (brak opisu) | `;` niedozwolony; klasy N/ND/I | G 296 |
| rejestr kluczy | 36 pozycji | 24 pozycje | G 326 d) |
| `KONIEC ROZDZIALU`, zdania skali | działają | pomijane jak komentarz | G 326–327 g, h) |
| słowa funkcji języka | mniej | więcej (nowe nazwy mogą kolidować z nazwami użytkownika) | G 327 i) |
| długość wiersza wydruku | 69 znaków | do 120 (drukarka) | W2 147–152; KO 24; JL 94 |
| zwroty | z ogonkami lub bez w druku | bez ogonków | p. §1.2 |

Pozostałe punkty Dodatku C (a: wstawki SAS niezgodne; c: długość słów a operacje logiczne; e: czołówki; j: adres bębna `I+I`/`2◊I`) nie dotyczą leksyki; podano w rozdz. 06, 08, 09, 10, 13.

---

## 9. Przypadki testowe (tokenizacja)

Oczekiwany wynik: ciąg tokenów po klasyfikacji znaków.

| # | Wejście | Wynik | Źródło |
|---|---|---|---|
| 1 | `L I N I A` | taki sam jak `LINIA` | G 17 |
| 2 | `SKOCZDO 1A`, `SKOCZ DO 1A` | ten sam zwrot `SKOCZ DO`, etykieta `1A` | G 21 |
| 3 | `ALF A = 1` | zmienna `ALFA` (spacja pomijana) | G 33 |
| 4 | `ALFABET`, `ALFA` | ta sama zmienna (4 znaki) | G 33 |
| 5 | `1 ALA)` ≡ `1ALA)` ≡ `1ALARM)` | etykieta `1ALA` | G 43 |
| 6 | `1.)` , `A12)` | błąd (kropka w etykiecie; litera na początku) | G 43 |
| 7 | `1A) 2B) A = 1` | dwie etykiety dla jednego zdania | G 43 |
| 8 | `CALKOWITE : A1,A2,A3, -` + `B1,K,L, -` + `Z` | lista `A1,A2,A3,B1,K,L,Z` | G 65 |
| 9 | `DRUKUJ (4) : 5,17,-241,-` + `4321,100` | lista `5,17,-241,4321,100` (minus pozostaje znakiem liczby; `,-` na końcu = przeniesienie) | G 112 |
| 10 | `SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1,2A7,-` + `NASTEPNY, 1A` | 6 etykiet; `1`: etykieta `1`; `2A7`: `2A7` | G 89 |
| 11 | `K) TO JEST KOMENTARZ` | zdanie pominięte w całości | G 177 |
| 12 | `: TO TEŻ JEST KOMENTARZ` | zdanie pominięte (też ze znakiem spoza KW6) | G 177 |
| 13 | `: :   - WSTAWKA -` | komentarz (parametr SMAD) | G 177 |
| 14 | wiersz z 121 znakami istotnymi | błąd translatora nr 1 | G 17, 378 |
| 15 | wiersz z samymi spacjami lub pusty | pominięty; nie liczy się przy błędach | G 17 |
| 16 | `A = 1;` | błąd: `;` niedozwolony | G 296 |
| 17 | `GDY A ] B : 1A, INACZEJ NASTEPNY` ≡ `GDY A > B : …` | ta sama relacja (para „2”) | G 296; JL 71 |
| 18 | `TEKST` + `  TO  JEST  TE` + `TEKST` + `  KST` + `DRUKUJ (1) : 1234` | wypisuje `TO  JEST  TE`, `KST` bez wiodących i końcowych spacji; w środku spacje zachowane | G 123–124 |
| 19 | `TEKST` + (wiersz pusty) + `MOWA` | wiersz pusty to tekst do wypisania; `MOWA` to błędne zdanie | G 124 |
| 20 | dane `CZYTAJ`: `DANE PROGRAMU:   to jest komentarz` + `A = 1.7` + `14` + `C : -7.2E-4` | wartości `A`=1.7, kolejna zmienna 14, `C`=-7.2E-4 (komentarze `DANE PROGRAMU:`, `A =`, `C :` pominięte) | G 130 |
| 21 | dane `TABLICA 1,2 : A`: `3.7 + 4.2 -3.2` + `A (1,0) = 3.5` + `A (1,1) : 14` | komentarze `A (1,0) =`, `A (1,1) :` pomijane; `14` ≡ `14.` | G 74 |
| 22 | ZAM-2: `K) BADANIE, CZY WARUNEK ZBIEŻ-` + `K)     NOŚCI JEST SPEŁNIONY` | dwa komentarze | W2 154 |
| 23 | ZAM-2: `WE, RTZ, UI, OP, ASDF, -` + `GHJK, KL, YXC` | jedna lista 8 nazw | C1 46 |

---

## 10. Wskazówki dla implementacji

**Co odwzorować dokładnie.**

1. **Klasyfikacja znaków KW6** z §1.1 (tabela I/N/ND); wszystko spoza 64 kodów to błąd. Przy źródle w Unicode: `×` i `◊` to mnożenie; gwiazdka JL drukowana jako „✱” to zwykłe `*` (KW6 ma jeden kod gwiazdki) i w tym repozytorium zapisujemy ją wyłącznie jako `*`. Zgodnie z §1.4 traktować `x` jako mnożenie tylko jako opcję (zmienna `X` istnieje, a JL pisze `2 x Z`), `≡`/`[` jako równoważność, `>`/`]` jako „większe”. `[wniosek]`
2. **Przygotowanie wiersza:** ucięcie na NL; zliczenie znaków istotnych (120); odrzucenie znaków N; wiersz pusty pomiń (nie licz do numeru wiersza w komunikatach).
3. **Wiersze specjalne rozpoznawane przed klasyfikacją:** komentarz (`:` lub `K)` jako pierwsze znaki istotne), przy czym spacje przed nimi są nieistotne `[wniosek]`.
4. **Przeniesienie:** po usunięciu znaków nieistotnych, jeśli wiersz kończy się na `,-` → doklej następny wiersz niepusty. Uwaga na `-241,-` (liczba ujemna, potem przeniesienie). Nie przenosić zdań, które tego nie dopuszczają (błąd nr 2).
5. **Konteksty surowe** (bez klasyfikacji znaków): parametr `TEKST` (następny wiersz, razem ze spacjami wewnątrz; początek i koniec obcięte z nieistotnych), `TEKST WIERSZY n` (następne `n` wierszy, puste liczone), dane `TABLICA`/`TABLICA OKTALNA` (do wiersza z `*`), dane `CZYTAJ` (osobny strumień), wstawki `JEZYK SAS` … `JEZYK SAKO`, czołówki. Lekser musi być sterowany z parsera (zna zwrot zdania) lub przetwarzać wiersz po wierszu z maszyną stanów. `[wniosek]`
6. **Etykiety i `*`:** prefiks wiersza `{ '*' | alnum+ ')' }*` z warunkiem, że pierwszy znak etykiety to cyfra, ułatwia rozdzielenie od `K)`. Etykieta znaczy 4 pierwsze znaki.
7. **Nazwy:** po usunięciu spacji, 4 znaki dla zmiennych/bloków/tablic, 3 dla funkcji definiowanych, podprogramów i funkcji języka [G 32]; rozpoznać po kontekście (nazwa z `(` po niej może być blokiem lub funkcją — [06](06-deklaracje-i-pamiec.md) §1).
8. **Zwroty:** dopasowywać pełne zwroty po usunięciu spacji, a nie dopuszczać skrótów; `LINII`/`SPACJI` jako warianty; brak słów zastrzeżonych (rozstrzyga składnia).
9. **Kodowanie wiersza dla `CZYTAJ WIERSZ`/`DRUKUJ WIERSZ`:** używać tablicy KW6 z §7.1 (A=21, 0=48, SP=1, NL=58) — to dane widoczne dla programu.

**Niedookreślone** (decyzje implementacyjne): wielkość liter (zalecane: składanie do wielkich), liczenie spacji w limicie 120, `x` jako mnożenie, który znak pary 1/2 jest „kanoniczny”, zachowanie przy `CR` w środku wiersza (nieistotny — pominąć), obsługa znaków spoza KW6 w komentarzach i tekstach (G przykład z „Ż” w komentarzu pokazuje, że komentarz nie jest klasyfikowany).

---

## 11. Pytania otwarte

1. **Limit wiersza ZAM-41: 120 (G 17, 378) czy 128 (SB 96)?** Czy limit liczy spacje (G: „znaków istotnych”; komunikat błędu nr 1 tego nie precyzuje)? Brak limitu dla ZAM-2.
2. **Para „1” (`'`, `?`) i para „2” (`]`, `>`):** G mówi „para znaków istotnych równoważnych”, ale nie podaje, który jest kanoniczny ani czy translator je w ogóle utożsamia w każdym kontekście (np. `?` w tekście `TEKST` jest wypisywany jako `?` czy `'`). [G 296]
3. **Znaczenie `<` (kod 16)** jako znaku nieistotnego: czy rzeczywiście wszędzie pomijany (także w `TEKST`)? W tekstach `TEKST` znaki nieistotne wewnątrz „są wypisywane” [G 123], więc `<` byłby wypisany jako znak o kodzie 16 `[wniosek]`.
4. **Granica komentarza w danych:** proza G/W2 mówi `=` i `:` (G dodatkowo NL), gramatyka W2 def. 47 `:` lub `-` [W2 197]; wielowierszowość komentarza w danych (W2: tak; G: NL kończy). `[sprzeczność]`
5. **Czy w ZAM-41 dwukropek w wierszu bez zwrotu, np. po etykiecie (`1) : TEKST`), jest komentarzem?** Źródła mówią o wierszach *zaczynających się* od `:`; zachowanie po etykiecie nie jest opisane.
6. **Glify DW2 w wierszu 61** („sl”/„al”/„§”), DW1 w wierszu 12 („Ł”) — niepotwierdzone (nie badano obrazu strony G 295). Wartość `W`=13 przy `Y` w Ferrantim uznana za błąd druku (§7.4).
7. **JL: „24 litery”** [JL 66] — oczywista pomyłka, ale może wskazywać na dalekopis bez dwóch liter; niepotwierdzone.
8. **Skracanie zwrotów** w zdaniach SAKO ZAM-41: źródła milczą (reguła „4 litery” dotyczy tylko czołówek).
9. **Limit i znaki w nazwach:** G mówi, że długość nazwy zależy tylko od wiersza; czy znaki `◊`, `'` mogą wystąpić w nazwach? Nie (tylko litery i cyfry) [G 32].
10. **Klasyfikacja LF jako „I”** (istotny) w tablicy G 295 przy jednoczesnym byciu końcem wiersza: nie wiadomo, jak traktować LF wewnątrz `TEKST` i danych (to koniec wiersza). `[wniosek]` — tak.
