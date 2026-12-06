# 11. Gramatyka formalna SAKO

Rozdział daje (1) wierny opis metajęzyka, którym W2 zapisał gramatykę SAKO, (2) przekład 65 definicji W2 na współczesny EBNF, (3) zbudowaną od zera gramatykę dialektu ZAM-41, (4) szkic struktury programu, (5) wskazówki dla parsera.

**Źródła.** Główne: W2 rozdz. 7 „Struktura syntaktyczna języka SAKO” (PDF 182–199). Dla ZAM-41: G Dodatek D „Spis zdań języka SAKO” (PDF 328–334), G Dodatek C (PDF 325–327) i ustalenia rozdz. [02](02-leksyka-znaki-kody.md)–[08](08-podprogramy-i-rozdzialy.md). **G nie ma gramatyki formalnej**, tylko postacie ogólne zdań z objaśnieniem parametrów, więc §3 jest w całości `[wniosek]` (z odsyłaczami do postaci ogólnych `[pewne]`). Mińsk-22 pominięty.

**Odsyłacze „str.” w Dodatku D G.** Numer „str. N” przy zdaniu w Dodatku D to numeracja druku głównego tekstu G; strona PDF to N + 12 (sprawdzone: `GDY A>B` str. 73 ↔ G 85; `CALKOWITE` str. 52 ↔ G 64; `ROZDZIAL` str. 200 ↔ G 212; `KONIEC` str. 207 ↔ G 219). Poniżej podane są już numery PDF.

---

## 1. Metajęzyk W2 (rozdz. 7 §1 „Symbolika opisu”, W2 182–188)

Opis wyrażeń SAKO to ciągi znaków dalekopisowych. Autorzy wprowadzają sześć oznaczeń [W2 182–187] `[pewne]`. A, B to dowolne wyrażenia (także pojedyncze znaki).

| # | Zapis W2 | Znaczenie wg W2 | EBNF |
|---|---|---|---|
| 1 | `{ A` / `{ B` (klamra pionowa, alternatywy w wierszach pod sobą) | „wyrażenie, które powstaje przez wybór jednego z wyrażeń A, B” | `A \| B` |
| 2 | `AB` | B napisane „bezpośrednio po” A; uogólnione na dowolną liczbę | konkatenacja |
| – | kombinacja 1 i 2 | nazywa się **strukturą** (zwrot rozstrzelony w druku) | |
| 3a | `<a>` (nawiasy kątowe) | **nazwa** wyrażenia, odróżniona od samego wyrażenia | symbol nieterminalny |
| 3b | `<a> :: = B` | wyrażenie B ma nazwę a; zapis nazywa się **definicją** | `a ::= B` |
| 4 | `A[B]`, `[B]A` | zamiast `{A / AB}`, `{A / BA}`; „Symbole [ , ] wskazują na [?]ożliwość opuszczenia zawartego w nich wyrażenia” | opcja `[ ]` |
| 5 | `⟦B⟧` | skrót za `<a> ::= { B / <a> , B }`, czyli `[<a> ,] B`; oznacza `B, B, ..., B` | lista rozdzielona przecinkami |
| 6 | `(KL)` | skrót za dwa znaki dalekopisu: „P.K.” (powrót karetki, tablica 1, wartość 30) i „LINIA” (nowa linia, wartość 13); „przejście do początku kolejnego wiersza formularza” | `NL` |

Dalsze ustalenia z tekstu [W2 183–187] `[pewne]`:

- **Rekurencja zamiast powtórzenia.** W2 nie ma klamer „zero lub więcej”. Ciąg zapisuje się rekurencyjnie, po obu stronach `::=` stoi definiowana nazwa: `<a> ::= [<a>] B` (przykład 7) oznacza `B`, `B B`, `B B B`, … . Przykład 5: `{ B / <a> B }` — to samo. Rekurencja jest zawsze **lewostronna**: `[<X> op] <Y>`. Stąd łączność lewostronna operatorów.
- **Indeksy (numery definicji).** Przy każdej nazwie w strukturze stoi numer definicji, np. `<całkowita,56>`; „ułatwia to odszukanie żądanej definicji” [W2 187]. To jedyne „indeksy” metajęzyka. Numer bywa pominięty przy powtórnym użyciu (`<proste wyr. bulowskie>` w def. 36) albo błędny (§2.4 poniżej). Indeks dolny `K₁` w rozdz. 8 oznacza klucze maszyny, nie metajęzyk.
- **Podkreślenia.** W druku nie ma znaków podkreślenia. Rozstrzelone litery (`s t r u k t u r ą`, `d e f i n i c j ą`) to wyróżnienie terminu w druku, a nie symbol metajęzyka [wniosek, W2 183, 184].
- **Przykład 8:** `BLOK(⟦<całkowita>⟧)` oznacza `BLOK (<całkowita>,<całkowita>, ...,<całkowita>)` [W2 187].
- **Wyrażenia nieopisane definicją** [W2 187–188]: `spacja` („znak nieistotny w programie SAKO, lecz istotny jako seperator danych wejściowych”), `<ciąg znaków, nie zawierający znaku : ani ->`, `<ciąg znaków, nie zawierający (KL)>` („których budowa wynika z nazwy”) oraz `<program w SAS,65>` (odsyłacz do Kompendium SAS).
- **Zapis w rozdz. 8** nie ma numerów definicji (`<adres pw>`).

**Wariant `⟦[ - (KL)] X⟧`.** W definicjach list (6, 12, 17, 18, 39, 8) lista ma postać `⟦[ - (KL)] X⟧`. Z reguły 5 (`[<a> ,] B`) i tej postaci wynika, że po przecinku wolno wstawić `-` i koniec wiersza, czyli **przeniesienie listy do następnego wiersza** `, -(KL)`. Zgadza się to z tekstem ZAM-2 („znak `-` po przecinku, oddzielającym ostatni symbol w górnym wierszu…” [C1 46; W2 111–112]) i z ZAM-41 (`,-` i NL [G 19]) `[wniosek]`. Lista z jawnym przeniesieniem to w tym rozdziale `LP(X)`.

**Konwencja EBNF w tym rozdziale.** Terminale: słowa kluczowe wielkimi literami bez cudzysłowów (spacje wewnątrz zwrotu nieistotne), znaki w apostrofach (`'('`). `[ ]` opcja, `{ }` zero lub więcej, `( | )` grupowanie. Nazwy nieterminali bez numerów, numer definicji w komentarzu `(* n *)`. `NL` = `(KL)`. Skróty list:

```
L(X)  ::= X { ',' X }                  (* W2: ⟦X⟧ *)
LP(X) ::= X { ',' [ '-' NL ] X }       (* W2: ⟦[ - (KL)] X⟧, wniosek *)
```

Znaki w druku W2: mnożenie `x`, potęga `*`, przypisanie bulowskie `≡` (rozmyte), relacja `≥ [?]` (rozmyta) [W2 191–194]. W druku rozdz. 7 słowa kluczowe mają polskie litery (`POWTÓRZ`, `ROZDZIAŁ`, `IDŹ`, `WEDŁUG`, `CAŁKOWITE`); kod wejściowy ich nie ma, więc w programach `POWTORZ` itd. ([02](02-leksyka-znaki-kody.md) §1.3, [06](06-deklaracje-i-pamiec.md) §1.1). W §2 zwroty podano bez ogonków.

---

## 2. Definicje 1–65 W2 jako EBNF (dialekt ZAM-2)

Znacznik `[?]` = układ nawiasów/klamer lub znak niepewny w druku. Przy każdym `[?]` podano oryginał z druku. Odsyłacz `[W2 n]` to strona PDF.

### 2.1. Leksyka: litery, cyfry, nazwy, numery, teksty (def. 51–55, 62–64)

```
litera        ::= 'A' | 'B' | … | 'Z'                              (* 64, W2 199 *)
cyfra         ::= '0' | … | '9'                                    (* 62, W2 198 *)
cyfra_okt     ::= '0' | … | '7'                                    (* 63, W2 199 *)
nazwa         ::= litera { litera | cyfra }                        (* 54, W2 197 [?] *)
numer         ::= cyfra { litera | cyfra }                         (* 55, W2 197 [?] *)
tekst         ::= <ciąg znaków bez NL>                             (* 51, W2 197 *)
wiersz        ::= tekst NL                                         (* 52, W2 197 *)
ciąg_wierszy  ::= wiersz { wiersz }                                (* 53, W2 197; w druku <wiersz,51> — literówka *)
```

- **Def. 54 [?]** — oryginał: `<nazwa,54> ::= { <litera,64> / <nazwa,54> { <litera,64> / <cyfra,62> } }`. Czytam: `litera | nazwa litera | nazwa cyfra` (zgodnie z [06](06-deklaracje-i-pamiec.md) §1.1). Nazwa ma więc znaki znaczące tylko do 4 (3 dla funkcji) — to reguła semantyczna, nie gramatyczna [W2 101].
- **Def. 55 [?]** — oryginał: `<numer,55> ::= { <cyfra,62> / <numer,55> { <litera,64> / <cyfra,62> } }`. Numer **zaczyna się od cyfry**.
- **Zamykający nawias numeru.** W def. 5 druk ma `[<numer,55>]` bez `)`, natomiast def. 22 ma `[<numer,55 >])`, a tekst W2 mówi: numer „oddziela się od rozkazu nawiasem zamykającym” (cyt. w [05](05-zdania.md) §1.3). Przyjęto `)` jako stałą część **etykiety w zdaniu** (def. 5), ale nie w odwołaniu `SKOCZ DO numer` (def. 8) `[wniosek]`.

### 2.2. Liczby i słowa bulowskie (def. 56–61)

```
całkowita     ::= cyfra [cyfra [cyfra [cyfra [cyfra]]]]            (* 56, W2 198: 1–5 cyfr *)
ciąg_cyfr     ::= cyfra { cyfra }                                  (* 58 *)
ułamkowa      ::= ciąg_cyfr '.' [ciąg_cyfr] | '.' ciąg_cyfr         (* 57, W2 198 [?] *)
                  (* warunek (przypis *): suma liczby cyfr obu ciągów ≤ 10 *)
znak_okt      ::= ['.'] cyfra_okt                                  (* 59 *)
słowo_bul_kr  ::= cyfra_okt znak_okt znak_okt znak_okt znak_okt znak_okt   (* 60: 6 cyfr okt. *)
słowo_bul_dł  ::= słowo_bul_kr ['.'] słowo_bul_kr                  (* 61: 12 cyfr okt. *)
```

- Def. 56 w druku: `[[[[<cyfra,62>]<cyfra;62>]<cyfra,62>]<cyfra,62>]<cyfra,62>` (z `;` w jednym miejscu — literówka). Układ zagnieżdżonych `[ ]` daje 1–5 cyfr. **Znak nie należy do `całkowita` ani `ułamkowa`**; znak pojawia się w kontekście (`[±]` w danych, kroku `POWTÓRZ`, `ZWIEKSZ SKALE`) albo jako jednoargumentowy w wyrażeniu (def. 27). Zob. [03](03-liczby-i-arytmetyka.md) §2.1.
- **Def. 57 [?]** — oryginał: `{ <ciąg cyfr,58> . [<ciąg cyfr,58>] / [<ciąg cyfr,58>] [<ciąg cyfr,58> }` (nawiasy niedomknięte; w raporcie „brak `]`?”). Druga alternatywa musi być `'.' ciąg_cyfr` (kropka zniknęła w druku) `[wniosek]`. W2 nie ma wykładnika `E` (zob. §3.4).
- Krótkie słowo bulowskie to cyfra oktalna i pięć znaków `[.]cyfra` — kropki są dowolnie wstawiane **przed** cyframi 2–6 (`77.66.55` w ZAM-41 ma inną regułę, zob. §3.4).

### 2.3. Zmienne, indeksy, wyrażenia arytmetyczne (def. 27–32, 15–16)

```
wyr_arytm     ::= [ [wyr_arytm] ( '+' | '-' ) ] iloraz              (* 27, W2 194 *)
iloraz        ::= [iloraz '/'] iloczyn                              (* 28 *)
iloczyn       ::= [iloczyn 'x'] potęga                              (* 29 *)
potęga        ::= [potęga '*'] proste_arytm                         (* 30; znak '*' rozmyty [?] *)
proste_arytm  ::= całkowita | ułamkowa | zmienna | wyr_funkcyjne
                | '(' wyr_arytm ')'                                 (* 31, W2 195 [?] *)
zmienna       ::= nazwa [ '(' L(wyr_arytm) ')' ]                    (* 32 *)
wyr_funkcyjne ::= nazwa '(' L( wyr_arytm | '*' nazwa | nazwa | pusty_arg ) ')'   (* 15, W2 192 [?] *)
pusty_arg     ::= '-'                                               (* 16, W2 192 [?]; glif rozmyty *)
```

- **Priorytety (od najniższego): `+`/`-` (jeden poziom) < `/` < `x` < `*` (potęga)**; wszystkie lewostronne. Zwróć uwagę, że `x` wiąże mocniej niż `/`: `a/b x c` = `a/(b x c)`. Dla ZAM-41 jest tak samo, z wyjątkiem poziomu `+`/`-` ([04](04-wyrazenia.md) §2).
- **Znak jednoargumentowy** (def. 27): wewnętrzne `[wyr_arytm]` jest opcjonalne, więc `[ znak ] iloraz` — znak wiąże **pierwszy iloraz**: `-2-4` = `(-2)-4` [W2 194; [04](04-wyrazenia.md) §2.4a].
- **Def. 31 [?]** — druk ma jako ostatnią alternatywę `< wyrażenie arytmetyczne, 27 >` bez nawiasów. Nawiasy `( )` są konieczne (inaczej gramatyka byłaby cyrkularna) `[wniosek]`; odczyt skanu to „wyr. w nawiasie”.
- **Def. 15 [?]** — oryginał: `<nazwa,54>(⟦{ <wyraż. arytm. 27> / *<nazwa,54> / <nazwa,54> / <pusty argument,16> }⟧)`. Alternatywa „samo `<nazwa>`” to prawdopodobnie funkcja/podprogram formalny `F ( )` (zob. ch. 08 §2.1: „po ich nazwach stawiamy parę nawiasów”). Jako `nazwa` bez nawiasów jest nierozróżnialna od `wyr_arytm → zmienna` `[wniosek]`.
- **Def. 16 [?]** — `<pusty argument,16> ::= -[?]`; w ZAM-41 pusty argument to kropka `.` [G 186, [08](08-podprogramy-i-rozdzialy.md) §3.2]; w W2 glif nieczytelny.
- Rozróżnienie `zmienna` / `wyr_funkcyjne` (obie `nazwa(...)`) nie wynika z gramatyki, tylko z deklaracji (blok vs funkcja) `[wniosek]`.

### 2.4. Wyrażenia bulowskie (def. 33–36, 10)

```
formuła_bul   ::= nazwa '≡' wyr_bul                                 (* 10, W2 191; '≡' rozmyty [?] *)
wyr_bul       ::= [wyr_bul '+'] koniunkcja                          (* 33 *)
koniunkcja    ::= [koniunkcja 'x'] przesunięcie                     (* 34; w druku „koniukmoja” *)
przesunięcie  ::= proste_bul { '*' wykładnik }                      (* 35, W2 195 [?] *)
wykładnik     ::= nazwa | całkowita | '(' '-' ( nazwa | całkowita ) ')'
proste_bul    ::= słowo_bul_kr | słowo_bul_dł | nazwa
                | '(' '-' proste_bul ')' | '(' wyr_bul ')'          (* 36, W2 195 [?] *)
```

- **Def. 35 [?]** — oryginał: `{ <proste wyr. bulowskie,36> / <przesunięcie,35> } [ * { (-{<nazwa,54>/<całkowita,56>}) / {<nazwa,54>/<całkowita,56>} } ]`. Czytam jako lewostronną rekurencję `(proste | przesunięcie) ['*' wykładnik]` = `proste {'*' wykładnik}`.
- **Def. 36 [?]** — w druku `( - < proste wyraż. bulowskie>` i `(< wyraż. bulowskie, 33>` bez zamykających `)`. Dodano `)`.
- **Negacja ma tu tylko jedną postać: `(-X)` na prostym wyrażeniu w nawiasie.** `wyr_bul` nie może zaczynać się od `-`. W ZAM-41 negacja jest szersza (§3.3). Zob. [04](04-wyrazenia.md) §5.3.
- Def. 36: słowo bulowskie to także **nazwa** (zmienna prosta, nie indeksowana).

### 2.5. Zdania (def. 4–5, 7–14, 17–26)

```
ciąg_zdań     ::= [ciąg_zdań] zdanie                                (* 4 *)
zdanie        ::= [ numer ')' ]                                     (* 5, W2 189 [?] — zob. §2.1 *)
                  ( deklaracja | rozkaz | zdanie_powtórz | komentarz ) NL
rozkaz        ::= rozkaz_sterujący | rozkaz_arytm | formuła_bul
                | rozkaz_we_wy | rozkaz_bębna                       (* 7 *)
```

Druk def. 5: klamra `{ deklaracja,6 / rozkaz,7 / zdanie powtórz,23 / komentarz,26 }` — wszystkie alternatywy w jednej klamrze, `(KL)` na końcu.

**Rozkazy sterujące (def. 8, W2 191) [?]**

```
rozkaz_sterujący ::=
    SKOCZ DO ( numer | NASTEPNY )
  | SKOCZ WEDLUG nazwa ':' LP( numer | NASTEPNY )
  | STOP ( numer | NASTEPNY )
  | IDZ DO ROZDZIALU ':' ( nazwa | całkowita )
  | GDY ( wyr_arytm relacja wyr_arytm | BYL NADMIAR | KLUCZ ( nazwa | całkowita ) )
        ':' ( numer | NASTEPNY ) ',' INACZEJ ( numer | NASTEPNY )
relacja          ::= '>' | '='                                      (* glif „≥ [?]” — wniosek z W2 134–135 *)
```

- Oryginał (skrót): `SKOCZ { DO { <numer,55> / NASTEPNEGO } / WEDŁUG <nazwa,54> : ⟦[ - (KL)]{ <numer,55> / NASTEPNY }⟧ }`, `STOP { <numer,55> / NASTEPNY }`, `GDY { { <wyr.arytm.27> { ≥ [?] } <wyr.arytm.27> } / BYŁ NADMIAR / KLUCZ { <nazwa,54> / <całkowita,56> } } { <numer,55> / NASTEPNY } INACZEJ { <numer,55> / NASTEPNY }`.
- Literówki/uproszczenia druku: `NASTEPNEGO` zamiast `NASTEPNY` (po `SKOCZ DO`; druk ma to jako literówkę „NASTEPNEGO”). Dwukropek po `GDY …` i przecinek przed `INACZEJ` w druku def. 8 nie są zapisane (układ klamer), ale występują w tekstach i przykładach (`GDY A>B : α, INACZEJ β` [W2 134]). Dodano je `[wniosek]`.
- Glif relacji w def. 8 jest rozmyty (`≥ [?]`). Tekst W2 134–135 zna tylko `>` i `=` [pewne]. Być może to dwa wiersze klamry `{ > / = }` `[wniosek]`.
- **W2 nie zawiera `WROC`** (zdanie podprogramu) w żadnej definicji rozkazu, choć występuje w tekście [W2 133 „WRÓĆ”] i w przykładach. Gramatyka W2 jest w tym miejscu niepełna `[pewne]`.

**Rozkazy arytmetyczne i operacyjne (def. 9, 13, 14, 17)**

```
rozkaz_arytm  ::= formuła_arytm | formuła_oper | rozkaz_skal       (* 9 *)
formuła_arytm ::= nazwa [ '(' L(wyr_arytm) ')' ] '=' wyr_arytm      (* 13, W2 192 [?] *)
formuła_oper  ::= ( PODSTAW ':' | '(' L( ['*'] nazwa ) ')' '=' ) wyr_funkcyjne   (* 14, W2 192 [?] *)
rozkaz_skal   ::= USTAW SKALE ( DZIESIETNE | BINARNE ) ':' ( nazwa | całkowita )
                | ZWIEKSZ SKALE ( DZIESIETNE | BINARNE ) O ( nazwa | ['-'] całkowita )
                  ':' LP(nazwa)                                     (* 17, W2 193 *)
```

- **Def. 13 [?]** (oryginał `<nazwa,54>[(⟦<wyr.arytm.27>⟧)] =<wyr.arytm., 27>`): nie obejmuje `F( ) = wyr` (wartość funkcji, `n( )=…` [W2 70, 115]) — pusta lista w nawiasie nie spełnia `L(wyr_arytm)` `[pewne: luka]`.
- **Def. 14 [?]**: lista wyników `( )=` (pusta; G i W2 70) też nie spełnia `L(...)` `[wniosek]`.

**Wejście/wyjście, bęben (def. 11, 12, 18–21)**

```
rozkaz_we_wy  ::= rozkaz_czytaj | rozkaz_drukuj | rozkaz_wydawniczy        (* 11 *)
rozkaz_czytaj ::= CZYTAJ ( [OKTALNIE] ':' LP(['*'] nazwa) | WIERSZ ':' L(nazwa) )   (* 18 *)
rozkaz_drukuj ::= DRUKUJ ( '(' ( nazwa | całkowita ) [ ( nazwa | całkowita ) ] ')' ':' lista_drukuj
                         | OKTALNIE | WIERSZ ':' L(nazwa) )         (* 19, W2 193 [?] *)
lista_drukuj  ::= L( nazwa [ '(' ( nazwa ['+' całkowita] | całkowita ) ')' ] )    (* 20 [?] *)
rozkaz_wydawniczy ::= TEKST ':' NL tekst
                    | TEKST WIERSZY całkowita ':' NL ciąg_wierszy
                    | ( SPACJA | LINIA ) [ ':' ( nazwa | całkowita ) ]   (* 21 *)
rozkaz_bębna  ::= ( CZYTAJ Z BEBNA | PISZ NA BEBEN ) OD ( nazwa | całkowita )
                  ':' LP(nazwa)                                     (* 12, W2 192 *)
```

- **Def. 19 [?]**: w druku brak przecinka między dwiema opcjonalnymi pozycjami w `( … )` (rozmiar pola `m`, `n` — zob. [07](07-wejscie-wyjscie.md) §2.3, ZAM-2 ma 1 lub 2 parametry formatu, ZAM-41 do 3); gałąź `OKTALNIE` w druku jest bez `: lista` (`DRUKUJ OKTALNIE ` kończy klamrę). Przyjmuję `:` + lista jak dla `CZYTAJ OKTALNIE` `[wniosek]`.
- **Def. 20 [?]** — oryginał: `⟦< nazwa,54>[( { < nazwa,54> [ +<całkowita,56>] } / { < całkowita,56> } ]⟧` (w raporcie: „brakuje `)`”). Element listy to nazwa z opcjonalnym **prostym** indeksem (`nazwa`, `nazwa+c` albo `c`); w ZAM-2 `DRUKUJ` nie przyjmuje wyrażeń [wniosek z tej definicji, nie z W2 147–152]. Liczba indeksów (lista przez przecinek) — druk pokazuje jeden.
- Def. 21: etykietę `TEKST WIERSZY` otwiera całkowita (w druku def. 21 `ciąg wierszy,53` odsyła do def. 53, która ma literówkę `<wiersz, 51>`).
- Def. 21 nie zawiera `STRONA` (zdanie ZAM-41, G 334).

**Powtarzanie i komentarz (def. 22–26)**

```
zdanie_powtórz ::= '*' zasięg_powtórz rozkaz_powtórz               (* 23 *)
zasięg_powtórz ::= ( zdanie_powtórz | [numer] ')' ) ciąg_zdań       (* 22, W2 194 [?]; w druku <zasięg powtórz,21> — literówka *)
rozkaz_powtórz ::= POWTÓRZ [ OD numer ] ':' nazwa '=' lista_powtórz   (* 24 *)
lista_powtórz  ::= pocz '(' krok ')' gran                            (* 25, W2 194 [?] *)
pocz, gran     ::= całkowita | nazwa | ułamkowa
krok           ::= ['-'] całkowita | nazwa | ['-'] ułamkowa
komentarz      ::= 'K' ')' tekst                                     (* 26 *)
```

- **Def. 22–23 [?]**: gramatyka W2 traktuje pętlę jako konstrukt zagnieżdżony: `*` + (wewnętrzna pętla lub znacznik `[numer])`) + zdania + `POWTÓRZ…`. Znacznik `*numer)` poprzedza treść, a `POWTÓRZ` zamyka ją, co zgadza się z ZAM-41 (`*)` … `POWTORZ`, [05](05-zdania.md) §6.2). `(KL)` wewnątrz tej struktury w druku nie jest wypisane `[wniosek]`. Spłaszczony odczyt: `zdanie` może zaczynać się od `{ '*' }` i znacznika, a `POWTÓRZ` jest zwykłym rozkazem.
- **Def. 25 [?]** — druk ma cztery wiersze klamry (trzeci duplikuje pierwszy) i przecinek po pierwszej `)`: `{ { <całkowita> }({ [-]<całkowita> }), { <całkowita> } } / { { <nazwa> }({ <nazwa> }) { <nazwa> } } / { { <ułamkowa> }({ [-]<ułamkowa> }) { <ułamkowa> } } / { { <nazwa> }({ <nazwa> }) { <nazwa> } }`. Przyjmuję `j(k)l` bez przecinka (przykłady `0(1)29` [W2 125]); jednorodność typów (całkowite albo ułamkowe) to warunek semantyczny.
- Komentarz def. 26: `K)` + tekst do końca wiersza; ZAM-2 nie zna komentarza z `:` (to dane wejściowe, def. 47).

### 2.6. Deklaracje (def. 6)

```
deklaracja ::=
    BLOK '(' L(całkowita) ')'                                       (* druk: bez listy nazw [?] *)
  | STRUKTURA '(' L( nazwa | całkowita ) ')' ':' LP(nazwa)
  | TABLICA '(' L(całkowita) ')' ':' nazwa NL blok_liczbowy NL '*'
  | TABLICA OKTALNA '(' L(całkowita) ')' ':' nazwa NL blok_oktalny NL '*'
  | CAŁKOWITE ':' LP( ['*'] nazwa | nazwa '(' ')' )
  | SKALA ( DZIESIETNA | BINARNA ) PARAMETROW ':' całkowita
  | JEZYK SAS NL program_SAS                                        (* 65, poza gramatyką *)
```

- **BLOK [?]**: druk def. 6 podaje `BLOK(⟦<całkowita,56>⟧)` **bez listy nazw bloków**, choć tekst i przykłady mają `BLOK (99) : B, C` [W2 116–117]. Luka druku; dopisuję `':' LP(nazwa)` `[pewne: z tekstu]`.
- `STRUKTURA` w def. 6: `(⟦{ <nazwa,54> / <całkowita,56> }⟧) : ⟦[ - (KL)]<nazwa,54>⟧`. W ZAM-2 argumenty są nazwami lub stałymi (nie wyrażeniami).
- `TABLICA OKTALNA`: w druku `⟦całkowita,56>⟧` (brak `<`) — literówka.
- Gwiazdka kończąca dane `TABLICA` stoi w osobnym wierszu: `… NL *` (def. 6, razem z `(KL)`).

### 2.7. Dane wejściowe i bloki (def. 40–50)

```
dane_wejściowe ::= [dane_wejściowe] ( blok_wejściowy NL '*' | jedn_wejściowa ) NL    (* 40, W2 196 *)
jedn_wejściowa ::= [komentarz_wej] ( [ '+' | '-' ] ( całkowita | ułamkowa )
                                   | słowo_bul_kr | słowo_bul_dł )
                 | tekst                                             (* 41, W2 196 [?]; w druku „<jedn. wejść.,40>” *)
blok_wejściowy ::= blok_liczbowy | blok_oktalny                      (* 42 *)
blok_liczbowy  ::= blok_całk | blok_ułam                             (* 43 *)
blok_całk      ::= [blok_całk] separator_wej [ '+' | '-' ] całkowita   (* 44 *)
blok_ułam      ::= [blok_ułam] separator_wej [ '+' | '-' ] ułamkowa    (* 45 *)
separator_wej  ::= ( spacja | NL ) [komentarz_wej]                   (* 46, W2 197 *)
komentarz_wej  ::= litera <ciąg znaków bez ':' i '-'> ( ':' | '-' )  (* 47 *)
blok_oktalny   ::= blok_kr | blok_dł                                 (* 48 *)
blok_kr        ::= [blok_kr] słowo_bul_kr                            (* 49 *)
blok_dł        ::= [blok_dł] słowo_bul_dł                            (* 50 *)
```

Def. 41 [?], oryginał (układ klamer): `{ [<komentarz wejść.47>] { [{ + / - }]{ <całkowita,56> / <ułamkowa,57> } } / <słowo bulowskie krótkie,60> / <słowo bulowskie długie,61> / < tekst, 51> }`. Nie jest jasne, czy `komentarz_wej` stoi przed każdą z trzech liczb, czy tylko przed liczbą ze znakiem. Dane wejściowe nie wchodzą w skład programu [W2 188]. Def. 44–45 w druku: `całkowita,56>` i `ułamkowa,57>` bez otwierającego `<`. W def. 47 komentarz zaczyna się od litery (żeby nie pomylić z liczbą) i kończy `:` lub `-`.

### 2.8. Podprogramy, rozdziały, program (def. 1–3, 37–39, 65)

```
program         ::= ( ciąg_rozdziałów | rozdział ) KONIEC [ ':' całkowita ] NL     (* 1, W2 189 *)
ciąg_rozdziałów ::= [ ciąg_rozdziałów [ KONIEC ROZDZIAŁU NL ] ]
                    ROZDZIAŁ ':' całkowita NL rozdział              (* 2, W2 189 [?] *)
rozdział        ::= ciąg_zdań ciąg_podprogramów                     (* 3 *)
ciąg_podprogramów ::= [ciąg_podprogramów] podprogram                (* 37, W2 195 *)
podprogram      ::= nagłówek_podprogramu NL ciąg_zdań               (* 38, W2 196 *)
nagłówek_podprogramu ::= PODPROGRAM ':' [ '(' LP(['*'] nazwa) ')' '=' ] nazwa
                         '(' LP( ['*'] nazwa | nazwa ) ')'          (* 39, W2 196 [?] *)
```

- **Def. 2 [?]** — oryginał: `<ciąg rozdziałów,2> ::= [<ciąg rozdziałów,2>[KONIEC ROZDZIAŁU (KL)]ROZDZIAŁ:<całkowita,56>(KL)<rozdział,3>` (nawias otwierający bez zamykającego). Dwa odczyty: (a) `KONIEC ROZDZIAŁU` **opcjonalne** (zamknięcie `]` przed `ROZDZIAŁ`), (b) obowiązkowe między rozdziałami (tak ma def. `<operacyjny ciąg rozdziałów>` [W2 201]). Tekst rozdz. 8: „każdy z wyjątkiem ostatniego zakończony jest napisem KONIEC ROZDZIAŁU” [W2 202]. Odczyt (a) akceptuje oba, więc nadaje się dla parsera `[wniosek]`.
- **Def. 3 [wniosek]** — druk nie ma `[ ]` wokół `ciąg_podprogramów`, a def. 37 jest rekurencją niepustą, co formalnie wymuszałoby ≥ 1 podprogram w **każdym** rozdziale. To zapewne pominięcie nawiasów: „Rozdział składa się z programu oraz pewnej liczby podprogramów” [W2 165, notatki], rozdział bez podprogramów jest powszechny.
- **Def. 39 [?]** — oryginał: `PODPROGRAM :[(⟦[*]<nazwa,54>⟧) -]<nazwa,54>(⟦{ [*] nazwa,54> / <nazwa,54> }⟧)`. Znak między listą wyników a nazwą jest w druku `-`; tekst W2 115 i przykłady mają `=` (`PODPROGRAM : (U,V,W) = TRY (X,Y,Z)`). Prawdopodobnie błąd przepisu lub druku `[wniosek]`. Alternatywa `<nazwa,54>` na liście argumentów to funkcja formalna `F ( )`; nawiasy też pominięto.
- **Def. 1:** program bez `ROZDZIAŁ` to jeden `rozdział`. Parametr `KONIEC : n` wskazuje rozdział startowy ([08](08-podprogramy-i-rozdzialy.md) §6.3).
- **Def. 65:** `<program SAS,65>` — „patrz Kompendium programowania w języku SAS”; poza zakresem [W2 199].

### 2.9. Programy taśmowe, operacyjne i mieszane (rozdz. 8, tylko skrót)

W2 rozdz. 8 definiuje jeszcze (bez numerów) [W2 201, 207]:

```
program_taśmowy        ::= program | program_operacyjny
program_operacyjny     ::= dyrektywa_L ( rozdział | operacyjny_ciąg_rozdziałów ) KONIEC [':' całkowita] NL
operacyjny_ciąg_rozdz  ::= [ operacyjny_ciąg_rozdz KONIEC ROZDZIAŁU NL ] dyrektywa_L ROZDZIAŁ ':' całkowita NL rozdział
dyrektywa_L            ::= 'L' ['1'] ['2'] ['*'] ['4'] ['P'] NL    (* wiersz bez spacji, W2 202 *)
program_mieszany       ::= [ ciąg_rozdziałów_S ] rozdział_końcowy   (* W2 207, szczegóły w rozdz. 10 *)
```

Znaczenie dyrektywy `L`, procedura wprowadzania i program awaryjny: [10](10-system-translator.md) (planowany), W2 202–221.

### 2.10. Tabela kontrolna: definicje i strony PDF

| Grupa | Definicje | W2 PDF | Uwaga |
|---|---|---|---|
| program, rozdział, zdanie | 1–5 | 189 | def. 2 [?] |
| deklaracja, rozkaz | 6–7 | 190 | def. 6 bez listy nazw dla `BLOK` |
| sterujące, bulowska | 8–10 | 191 | 8 i 10 [?] |
| we/wy, bęben, arytm., operacyjna | 11–16 | 192 | 13, 14, 16 [?] |
| skalujące, czytaj, drukuj, wydawnicze | 17–21 | 193 | 19, 20 [?] |
| powtórz, komentarz, wyrażenia 27–30 | 22–30 | 194 | 25, 30 [?]; literówka w 22 |
| proste, zmienna, bulowskie, ciąg podpr. | 31–37 | 195 | 35, 36 [?] |
| podprogram, dane wejściowe | 38–45 | 196 | 39, 41 [?] |
| separator…numer | 46–55 | 197 | 53 literówka, 54, 55 [?] |
| całkowita…cyfra | 56–62 | 198 | 56, 57 [?] |
| cyfra okt., litera, SAS | 63–65 | 199 | 63/64: klamry pionowe w jednym wierszu |

Literówki druku rozdz. 7: `<wiersz, 51>` w def. 53 (powinno 52); `<zasięg powtórz,21>` w def. 22 (powinno 22); `<jedn. wejść.,40>` w def. 41 (powinno 41); `< program w SAS, 66 >` w def. 6 (powinno 65); `koniukmoja` (def. 34), `seperator` (def. 46), `NASTEPNEGO` (def. 8), `<cyfra;62>` (def. 56); wyrazy w tekście „wejśoia”, „bulowska”, „pojedyńcza”.

---

## 3. Gramatyka ZAM-41 (EBNF) `[wniosek]`

Zbudowana z postaci ogólnych w G Dodatek D (PDF 328–334; poniżej „D”), z uzupełnieniem ustaleń rozdz. 02–08. Każdy fragment ma odsyłacz do strony PDF G, na której zdanie jest opisane. Pewność składni zdania = `[pewne]` (postać ogólna z D), pewność **reguł pomocniczych** (np. jak złożyć listę) = `[wniosek]`. Konwencje EBNF jak w §1.

### 3.1. Poziom wiersza (leksyka robocza)

Reguły z [02](02-leksyka-znaki-kody.md): wiersz ≤ 120 znaków istotnych, spacje nieistotne (poza `TEKST`, komentarzem, danymi, wstawką SAS), wiersz pusty pomijany, zdanie zaczyna się w nowym wierszu, lista kończąca się `,-` + NL jest przenoszona [G 17–19].

```
nazwa      ::= litera { litera | cyfra }          (* G 32; znaczące 4 znaki, funkcje i podprogramy 3 *)
etykieta   ::= cyfra { litera | cyfra }           (* G 42; znaczące 4 znaki *)
calk       ::= cyfra { cyfra }                    (* 0 … 8 388 607, G 22 *)
ułam       ::= (patrz §3.4)
okt        ::= cyfra_okt { ['.'] cyfra_okt }      (* 1–8 cyfr krótka, 9–16 długa; kropka nie na końcu, G 26–28 *)
NASTEPNY   -- zamiast etykiety w zdaniach sterujących [G 42]
```

**Prefiks zdania (etykiety i wskaźniki zasięgu powtarzania) [G 42–43, 90–92]:**

```
prefiks    ::= { '*' | [ etykieta ] ')' }          (* np. "1A)", "* * 1A)", "1A)* *", "* * *)" *)
zdanie     ::= prefiks [ '\'' | '?' ] treść NL       (* ' i ? = translacja warunkowa, G 221 *)
```

`')'` bez etykiety ma sens tylko po `'*'` (wskaźnik `*)`); `*4)` ≡ `4) I = 0` [G 96]. Etykiet nie wolno stawiać przed `ROZDZIAL` i `JEZYK SAKO` [G 43]. Etykieta może stać w osobnym wierszu przed zdaniem (§3.5).

### 3.2. Program, rozdział, podprogram

```
program         ::= czołówka program_sako                           (* G 326 e), rozdz. 10 *)
program_sako    ::= rozdział { nagł_rozdziału rozdział } KONIEC [':'] [calk] NL     (* G 219 *)
nagł_rozdziału  ::= ROZDZIAL [':'] calk NL                            (* G 333, 0–32000 *)
rozdział        ::= { zdanie } { podprogram }
podprogram      ::= nagłówek_podprogramu NL { zdanie }                (* trwa do następnego PODPROGRAM/ROZDZIAL/KONIEC, G 192 *)
nagłówek_podprogramu
                ::= PODPROGRAM [':'] [ '(' [ LP(['*'] nazwa) ] ')' '=' ] nazwa
                    [ '(' LP( nazwa | '*' nazwa | nazwa '(' ')' ) ')' ]      (* D 332, G 192, 198 *)
```

Uwagi:
- Pierwszy `rozdział` bez `ROZDZIAL` to rozdział 0 [G 212]. Między rozdziałami „nie mogą występować żadne informacje” [G 326 e)] — komentarze wolno [JL 86]. `KONIEC ROZDZIALU` jest „zbędne i pomijane” [G 327 h)], czyli parser może je zaakceptować i zignorować.
- `PODPROGRAM AL1 (…)` bez dwukropka występuje w druku [G 198]; dwukropek po zwrocie jest zwykle `[:]`. Pusta lista wyników: `( )=` albo samo `=` [G 184, 203] (zob. [08](08-podprogramy-i-rozdzialy.md) §2.1).
- Lista formalnych: zmienna prosta, `*` blok, `F( )` funkcja/podprogram (nie wyrażenie: `PODPROGRAM : ALA (A (3)* 2)` jest błędem [G 199]).

### 3.3. Wyrażenia

Wyrażenia arytmetyczne ZAM-41 (gramatyka gotowa do parsera: [04](04-wyrazenia.md) §9.1), tu powtórzona dla kompletności:

```
wyr_arytm    ::= [ '+' | '-' ] suma                                   (* znak obejmuje CAŁE wyrażenie, G 56–57 *)
suma         ::= różnica { '+' różnica }
różnica      ::= iloraz  { '-' iloraz }
iloraz       ::= iloczyn { '/' iloczyn }
iloczyn      ::= potęga  { '◊' potęga }                               (* ◊ obowiązkowe; w drukach też 'x', '×' *)
potęga       ::= pierwotne { '*' pierwotne }
pierwotne    ::= stała_dz | nazwa | nazwa '(' L(arg) ')' | '(' wyr_arytm ')'
arg          ::= wyr_arytm | '*' nazwa | nazwa '(' ')' | '.'          (* ostatnie 3: tylko w wywołaniach podprogramów, G 180 *)
```

Wyrażenia logiczne ZAM-41 ([04](04-wyrazenia.md) §5.2, §9.3; G 140–151):

```
wyr_log      ::= składnik_log { '+' iloczyn_log }                     (* dalszy składnik bez wiodącego '-', chyba że w nawiasie, G 148–149 *)
składnik_log ::= [ '-' ] iloczyn_log                                  (* negacja obejmuje cały iloczyn, G 147–148 *)
iloczyn_log  ::= przesunięcie { '◊' przesunięcie }
przesunięcie ::= pierwotne_log { '*' wykładnik }
wykładnik    ::= calk | nazwa | '(' '-' ( calk | nazwa ) ')'          (* całkowite, G 142–143 *)
pierwotne_log::= okt | nazwa | '(' wyr_log ')'                        (* tylko zmienna PROSTA, G 141 *)
```

Dla logicznych priorytet: `*` > `◊` > `-` (negacja) > `+` [G 148, 150, [04](04-wyrazenia.md) §5.2]. Relacje (G 85, 87): `GDY a ('>' | ']') b …` i `GDY a '=' b …`, `a` i `b` arytmetyczne.

### 3.4. Stałe

```
całkowita    ::= calk                                                 (* 0 … 8 388 607 bez znaku; znak w wyrażeniu, G 22 *)
stała_dz     ::= ułamkowa | całkowita                                 (* w wyrażeniu arytmetycznym *)
ułamkowa     ::= ( cyfry '.' [cyfry] | '.' cyfry ) [ 'E' [ '+' | '-' ] calk ]    (* G 24–25: dokładnie jedna kropka, wykładnik E *)
                  | calk 'E' [ '+' | '-' ] calk                       (* „całkowita z wykładnikiem” jest ułamkowa *)
```

Różnica z W2: W2 ma `całkowita` ≤ 5 cyfr i `ułamkowa` bez `E`, za to z warunkiem ≤ 10 cyfr łącznie [W2 198]. ZAM-41: zakres całkowitych 2²³−1, wykładnik `E`, liczby oktalne 1–8 / 9–16 cyfr z kropkami **gdziekolwiek wewnątrz** (W2: `cyfra_okt` i pięć `[.]cyfra_okt`). Spacje w liczbach nieistotne, a w **danych** `CZYTAJ` spacja jest separatorem [G 130].

### 3.5. Zdania: lista alternatyw `<treść>`

Skrót: `E` = etykieta lub `NASTEPNY`; `wc` = wyrażenie arytmetyczne całkowite; `wa` = wyrażenie arytmetyczne. Strony PDF G w nawiasach (D = Dodatek D). Dwukropek `[:]` jest nieistotny po wielu zwrotach [G 328–334].

```
treść ::=
  (* przypisujące — brak zwrotu, rozpoznaje je składnia [G 328] *)
    nazwa [ '(' L(wa) ')' ] '=' wa                                    (* G 87 (str. 75) *)
  | nazwa '[' wyr_log                                                  (* G 140 (str. 128) — zmienna PROSTA *)
  | nazwa '(' L( wc | '=' nazwa ) ')' '=' wa                          (* wielokrotne, G 99 *)
  | nazwa '(' ')' '=' wa                                              (* wartość funkcji, G 207 *)
  | nazwa '(' ')' '[' wyr_log                                         (* G 210 *)
  | PODSTAW [':'] nazwa '(' [ LP(arg) ] ')'                            (* G 189 *)
  | '(' [ LP(['*'] nazwa) ] ')' '=' nazwa '(' [ LP(arg) ] ')'          (* operacyjna, G 180 *)
  (* sterujące [G 329] *)
  | SKOCZ DO [':'] E                                                   (* G 82 *)
  | SKOCZ WEDLUG wc ':' LP(E)                                          (* G 89 *)
  | POWTORZ [ OD etykieta ] ':' nazwa '=' j '(' k ')' l               (* G 90; j: zmienna lub liczba ze znakiem; k, l: wa *)
  | GDY wa ( '>' | ']' ) wa ':' E ',' INACZEJ E                        (* G 85 *)
  | GDY wa '=' wa ':' E ',' INACZEJ E                                  (* G 87 *)
  | GDY BYL NADMIAR ':' E ',' INACZEJ E                                (* G 103 *)
  | GDY KLUCZ wc ':' E ',' INACZEJ E                                   (* G 105 *)
  | STOP [':'] E                                                       (* G 107 *)
  | WROC                                                               (* G 191 *)
  (* deklaracje [G 330–332] *)
  | CALKOWITE ':' LP( nazwa | '*' nazwa | nazwa '(' ')' )              (* G 64 *)
  | BLOK '(' L(wc_stałe) ')' ':' LP(nazwa)                             (* G 66 *)
  | STRUKTURA '(' L(wc) ')' ':' LP(nazwa)                              (* G 79 *)
  | TABLICA '(' L(wc_stałe) ')' ':' nazwa NL dane_tabl NL '*'          (* G 72 *)
  | TABLICA OKTALNA '(' L(wc_stałe) ')' ':' nazwa NL dane_okt [NL '*'] (* G 76; D nie pokazuje '*', rozdz. 06 §4.4 tak *)
  | TEKST [':'] NL tekst                                               (* G 123 *)
  | TEKST WIERSZY calk [':'] NL { wiersz }                             (* G 125; calk wierszy *)
  (* wejście-wyjście [G 333–334] *)
  | CZYTAJ ':' LP( nazwa | '*' nazwa )                                  (* G 129 *)
  | CZYTAJ WIERSZ ':' LP(nazwa)                                         (* G 134 *)
  | CZYTAJ OKTALNIE ':' LP( nazwa | '*' nazwa )                         (* G 136 *)
  | DRUKUJ '(' wc [ ',' wc [ ',' wc ] ] ')' ':' LP(wa)                  (* G 110 *)
  | DRUKUJ WIERSZ ':' LP(nazwa)                                         (* G 127 *)
  | DRUKUJ OKTALNIE ':' LP(wa)                                          (* G 138 *)
  | SPACJA [':'] [wc]  | SPACJI … | LINIA [':'] [wc] | LINII … | STRONA (* G 118–122 *)
  (* bęben i taśmy magnetyczne [G 330–331] — NOWE w ZAM-41 *)
  | PISZ NA BEBEN OD wc ':' LP( nazwa | '*' nazwa )                     (* G 152 *)
  | CZYTAJ Z BEBNA OD wc ':' LP( nazwa | '*' nazwa )                    (* G 155 *)
  | OTWORZ wc [ ',' ( '*' | nazwa ) ] ':' nazwa [ ',' wc [ ',' wc ] ]   (* G 160 *)
  | ZAPISZ wc [ ',' nazwa ] ':' LP(nazwa)                               (* G 163 *)
  | ZAMKNIJ '(' ( 'S' | 'Z' ) ')' wc                                    (* G 166 *)
  | ZNAJDZ wc ':' nazwa [ ',' wc ]                                      (* G 167 *)
  | POSUN wc ':' wc                                                     (* G 169 *)
  | POBIERZ wc [ ',' wa ] ':' LP(nazwa)                                 (* G 170 *)
  | ZMIEN wc                                                            (* G 172 *)
  (* rozdziały [G 333] *)
  | ROZDZIAL [':'] calk
  | KONIEC [':'] [calk]
  | IDZ DO ROZDZIALU [':'] ( calk | wc )                               (* G 215; wc od edycji BCS(A), G 278 *)
  (* wstawki i komentarze [G 333] *)
  | JEZYK SAS [':'] [ LP( nazwa | '*' nazwa ) ] NL <wstawka SAS> JEZYK SAKO     (* G 178 *)
  | BIBLIOTEKA [':'] nazwa                                              (* G 174 *)
  | PRZESTAW                                                            (* G 175 *)
  | 'K' ')' tekst  |  ':' tekst                                        (* komentarz, G 177 *)
```

Uwagi do listy:
- `E` w `GDY` jest obowiązkowe po obu stronach (`INACZEJ` zawsze) [05](05-zdania.md) §4.1. `STOP` w D ma parametr `E`; czy bywa bez niego — [05](05-zdania.md) §9 (tu przyjąć `[E]`) `[wniosek]`.
- `BLOK`, `TABLICA`: D mówi „wyrażenia całkowite liczbowe” (dosł. D 330–331: „I1,I2,... - wyrażenia całkowite liczbowe”), a rozdz. 06 §3.4 rozstrzyga, co to znaczy (stałe czy wyrażenia); zapisano `wc_stałe`.
- `STRUKTURA`: D mówi „wyrażenie arytmetyczne całkowite” — wyrażenia dopuszczone [G 332; [06](06-deklaracje-i-pamiec.md) §5].
- W `DRUKUJ` D podaje `I1 [,I2 [,I3]]` jako wyrażenia całkowite; lista drukowana to wyrażenia arytmetyczne (nie tylko nazwy, jak w W2 def. 20) [G 333].
- Taśmy (`OTWORZ…ZMIEN`): składnia z D; semantyka — [09](09-beben-tasmy.md) (planowany). Numery stron PDF G przy taśmach liczone z „str. N + 12” (D 330–331: 148, 151, 154, 155, 157, 158, 160) i to **przeliczenie własne**.
- `NIWELUJ NADMIARY` **nie jest zdaniem SAKO**, tylko zdaniem czołówki translatora ([05](05-zdania.md) §7, [10](10-system-translator.md)); nie ma go w §3.5.
- Pozostałe przeliczone PDF: `PODSTAW` str. 177 → 189, `SKOCZ DO` 70 → 82, `SKOCZ WEDLUG` 77 → 89, `STOP` 95 → 107, `WROC` 179 → 191, `TABLICA` 60 → 72, `TEKST` 111 → 123, `CZYTAJ` 117 → 129, `DRUKUJ` 98 → 110, `K)` 165 → 177, `IDZ DO ROZDZIALU` 203 → 215.

### 3.6. Różnice względem W2 (zestawienie)

| Cecha | W2 / ZAM-2 | ZAM-41 | Źródła |
|---|---|---|---|
| `+` i `-` | jeden poziom, lewostronne (def. 27) | **`-` wiąże mocniej niż `+`**: `a+b-c` = `a+(b-c)` | [W2 194], [04](04-wyrazenia.md) §2.4b, §9.1 |
| znak jednoargumentowy | wiąże pierwszy iloraz: `-2-4` = −6 | obejmuje całe wyrażenie: `-2-4` = `-(2-4)` = 2 | [W2 194], [G 56–57], [04](04-wyrazenia.md) §2.4a |
| mnożenie, potęga | `x`, `*` | `◊` (też `x`, `×` w drukach), `*` | [02](02-leksyka-znaki-kody.md) §1.4 |
| relacje `GDY` | `>`, `=` (glif def. 8 rozmyty) | `>` ≡ `]`, `=`; nie ma `<`, `≥`, `≠` | [W2 134–135], [G 85, 87], [SB 44] |
| parametr `GDY KLUCZ` | nazwa lub całkowita | wyrażenie całkowite | [W2 191], [G 105, 329] |
| przypisanie bulowskie | `≡` | `[` (M-2) lub `≡` | [JL 28–31, 70] |
| wyrażenia bulowskie | negacja tylko `(-prosty)`; słowa 6/12 cyfr okt. (18/36 bitów) | negacja obejmuje iloczyn; słowa 24/48 bitów; okt. 1–8/9–16 cyfr | [W2 195], [G 140–151] |
| wskaźnik zasięgu `POWTÓRZ` | zagnieżdżona konstrukcja `*…POWTÓRZ` (def. 22–23) | płaski wskaźnik `*)`, ciąg `* * *)` | [W2 194], [G 90–92] |
| parametry `POWTORZ` | `j`, `l` liczba bez znaku lub zmienna; `k` liczba ze znakiem lub zmienna | `j` zmienna lub liczba ze znakiem; `k`, `l` wyrażenia | [W2 194], [G 90, 329] |
| etykieta | `numer` + `)` | etykieta + `)`; `NASTEPNY` | [W2 197], [G 42] |
| komentarz | `K)` | `K)` albo `:` | [W2 194], [G 333] |
| liczby | całkowita ≤ 5 cyfr; ułamkowa stałoprzecinkowa bez `E` | całkowita ≤ 8 388 607; zmiennoprzecinkowa z `E` | [W2 198], [G 22–25] |
| nagłówek podprogramu | `PODPROGRAM : (wyniki) = n (arg)` | to samo; pusta lista wyników `( )=` lub `=` | [W2 196], [G 198, 203] |
| pusty argument | `-` [?] | `.` | [W2 192], [G 180, 186] |
| `DRUKUJ` | 1–2 parametry `(m,n)`; lista = nazwy z prostym indeksem | 1–3 wyrażenia; lista = wyrażenia | [W2 193], [G 333] |
| przypisanie wielokrotne `A(=I,…)=B` | brak w gramatyce | jest | [G 99, 328] |
| wartość funkcji `F( )=a` | brak w def. 13 (jest w tekście) | jest | [W2 115], [G 207] |
| początek programu | bez czołówki | czołówka systemu i translatora przed programem | [G 326 e)] |

**Zdania nowe w ZAM-41** (nie ma ich w def. 6–21 W2): zdania **taśm magnetycznych** `OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN` [G 330–331, 325], `STRONA`, `BIBLIOTEKA`, `PRZESTAW`, `JEZYK SAKO` (zakończenie wstawki SAS) [G 333–334], translacja warunkowa (apostrof, `?`) [G 221]. **Zdania rozszerzone** (są już w W2): `GDY KLUCZ` z wyrażeniem, `PISZ NA BEBEN`/`CZYTAJ Z BEBNA` z wyrażeniem całkowitym (jednostka bębna: słowo krótkie, G 327 j), przypisanie wielokrotne i `F( )=`, `DRUKUJ` do 3 parametrów. `STRUKTURA` i `TABLICA OKTALNA` są już w W2 (def. 6), ale `STRUKTURA` w ZAM-41 przyjmuje wyrażenia [G 332].

**Zdania usunięte lub zignorowane w ZAM-41** [G 326–327 g, h]: `SKALA DZIESIETNA/BINARNA PARAMETROW`, `USTAW SKALE …`, `ZWIEKSZ SKALE …` — „translator je rozpoznaje jako zdanie poprawne i pomija” (jak komentarz); `KONIEC ROZDZIALU` — pomijane; funkcja `SKL(.)` — błąd. `NIWELUJ NADMIARY` i `URUCHAMIANIE` należą do czołówki.

---

## 4. Struktura programu

```
program (ZAM-41)
 ├─ czołówka systemu (JOM, zdania rozdzielone ';', kończy '.')           [G 226]   → rozdz. 10
 ├─ czołówka translatora (zdania w wierszach, dwukropek, przecinki)      [G 234]   → rozdz. 10
 └─ program SAKO
     ├─ rozdział 0 (bez ROZDZIAL)   = zdania programu głównego + podprogramy
     ├─ ROZDZIAL n  … rozdział      = zdania + podprogramy   (kolejne)
     └─ KONIEC [: n]               (n = rozdział startowy)
```

- Program ZAM-2 (W2 def. 1): bez czołówki; `rozdział` albo `ciąg_rozdziałów`, potem `KONIEC [: n]`. Taśma operacyjna ma przed każdym rozdziałem `dyrektywę L` ([10](10-system-translator.md)).
- Rozdział = **program główny** (zdania, wykonywane od pierwszego) + **podprogramy** (po głównym, każdy kończy się `WROC` lub `STOP`) [G 192–195; [08](08-podprogramy-i-rozdzialy.md) §2.2]. Granica głównego i pierwszego podprogramu: zdanie `PODPROGRAM`.
- Nazwy, etykiety, deklaracje i podprogramy są lokalne dla rozdziału (nazwy bloków przenosi się jawnie, [08](08-podprogramy-i-rozdzialy.md) §6.6).
- `KONIEC` występuje raz, na końcu całego programu; w czołówce translatora istnieje inne zdanie `KONIEC` (kończy czołówkę) — nie mylić.

---

## 5. Wskazówki dla implementacji parsera `[wniosek]`

**Model analizy.** Gramatyka jest **liniowa**: zdanie = jeden wiersz (albo wiersze listy przez `,-`, albo wiersze danych dla `TABLICA`, `TEKST`, SAS). Najprościej: wczytaj wiersz, usuń znaki nieistotne (poza kontekstami surowymi, [02](02-leksyka-znaki-kody.md) §10 pkt 5), odetnij prefiks etykiet i `*`, rozpoznaj zwrot, parsuj resztę zejściem rekurencyjnym.

**Czy LL(1)?**
- **Wyrażenia:** po zamianie lewostronnej rekurencji na pętle — **LL(1)** (każdy poziom decyduje po jednym znaku: `+ - / ◊ *` lub koniec). Stała to jeden znak nagłówka (cyfra, `.`, litera, `(`, `-`, `+`). Znak jednoargumentowy ZAM-41 tylko na początku wyrażenia (`[±] suma`), więc bez konfliktu.
- **Zdania — nie LL(1) na poziomie znaków.** Rozpoznanie zdania wymaga:
  1. **dopasowania zwrotu po usunięciu spacji** (najdłuższy zwrot z tabeli [02](02-leksyka-znaki-kody.md) §6.2); ten krok to leksykalny „lookahead o zmiennej długości” (do ok. 17 znaków, `IDZDOROZDZIALU`);
  2. **odróżnienia przypisania od zdań ze zwrotem**, bo przypisanie nie ma zwrotu [G 328]. Dla `A(I+1) = B` parser musi przejść zbilansowany nawias `A( … )` zanim zobaczy `=` albo `[`; to nieograniczony lookahead (LL(*)), ale tani: wystarczy skanować wiersz;
  3. **rozstrzygnięcia po pierwszym znaku:** `(` zaczyna wyłącznie formułę operacyjną `( … ) = F(…)`; cyfra zaczyna etykietę; `*` wskaźnik; `K)` komentarz; `:` komentarz; litera — zwrot lub przypisanie.
- **Typ prawej strony** (`=` arytmetyczna vs `[` logiczna) wynika z operatora po lewej stronie: LL(1) po lewej stronie.
- **`nazwa ( … )`** w wyrażeniu: indeks czy funkcja — **predykat semantyczny** z tablicy symboli (deklaracje `BLOK`/`TABLICA`/`STRUKTURA` vs `PODPROGRAM`/funkcje języka, [04](04-wyrazenia.md) §9.1).

**Tokenizacja zwrotów ze spacjami.** Spacje są nieistotne wszędzie poza surowymi kontekstami, więc `SKOCZ DO`, `SKOCZDO`, `S K O C Z DO` to ten sam zwrot [G 21]. Dopasowuj po usunięciu spacji. Zwroty wielowyrazowe (`TEKST WIERSZY`, `GDY BYL NADMIAR`, `TABLICA OKTALNA`) — najdłuższe dopasowanie; wybór wariantu potwierdza kolejny znak (`TABLICA` + `'('`, `TABLICAOKTALNA` + `'('`). Pary `LINIA`/`LINII`, `SPACJA`/`SPACJI` — warianty [G 118, 120].

**Kolizje nazwa ↔ zwrot** (zwroty nie są słowami zastrzeżonymi, G 32):
- `GDYA = B : 1, INACZEJ 2` po usunięciu spacji wygląda jak przypisanie do `GDYA`; dopiero `:` i `INACZEJ` w prawej części wykluczają przypisanie. Zalecany algorytm: **najpierw spróbuj zwrotu z pełną składnią zdania, a przy niepowodzeniu przypisania** (cofnięcie o jeden poziom, bez kosztów).
- `STOP = 3`, `LINIA = 1`, `GDY (2) = 5` (zmienna/blok nazwany jak zwrot): reszta po zwrocie nie pasuje do składni zwrotu (`=` zamiast `:`/etykiety), więc przypisanie wygrywa. `DRUKUJ (3) : A` vs element bloku `DRUKUJ(3)` — rozstrzyga `:` po nawiasie `[wniosek]`.
- `CZYTAJ WIERSZ :` vs `CZYTAJ : WIERSZ` — po zwrocie `CZYTAJWIERSZ` stoi `:`, a przy `CZYTAJ :` — `:` zaraz po `CZYTAJ`; kolejność znaków rozstrzyga.
- `SKOCZ DO [:] E` / `STOP [:] E`: po usunięciu spacji `STOP1A` — kolizji z przypisaniem nie ma, bo nie ma `=`.
- Nazwa funkcji języka jako zmienna prosta (`SIN = 2`) — odróżnia nawias [06](06-deklaracje-i-pamiec.md) §1.5.
- ZAM-2 W2: mnożenie `x` w druku to ta sama litera co zmienna `X`; po usunięciu spacji `A x B` ≡ nazwa `AXB`. Dla źródeł ZAM-2 trzeba znaku `×`/`◊` albo spacji zachowanych do tokenizacji (pytanie 7).
- `K)` (komentarz) vs etykieta/wskaźnik `)`: etykieta zaczyna się cyfrą, więc `K)` jest jednoznaczne.

**Przeniesienie `,-`.** Wykrywaj je **przed** parsowaniem wyrażeń: `,-` + NL kończące wiersz to przeniesienie, a `-241` w `5,17,-241,-` to liczba ujemna ([02](02-leksyka-znaki-kody.md) §2). Zasięg: dla zdań z listą wyraźnie dopuszczoną [G 19].

**Kontekst typu liczby.** `77` jest dziesiętne w wyrażeniu arytmetycznym i ósemkowe w `wyr_log`, w `TABLICA OKTALNA` i w danych `CZYTAJ OKTALNIE`; parser musi znać kontekst (po `[` albo w deklaracji). Stała oktalna w wyrażeniu arytmetycznym jest błędem [G 47, 63].

**Operatory wieloznaczne.** `*` jest potęgą (arytmetyka), przesunięciem (logiczne), wskaźnikiem zasięgu (prefiks), prefiksem bloku (`*A`) i terminatorem danych `TABLICA`. `]` to relacja `>` w `GDY`, a `[` — przypisanie logiczne. `:` to komentarz tylko jako pierwszy znak istotny wiersza, w pozostałych miejscach separator parametrów. `.` to kropka dziesiętna, separator cyfr oktalnych albo pusty argument (`(.)`).

**Błędy.** Dla G wystarcza klasyfikacja „wiersz nie jest zdaniem” (błąd 2, [G 378]); zdań niepoprawnych nie tłumaczy się, ale analiza trwa dalej [W2 204–205].

---

## 6. Pytania otwarte

1. **Gramatyka ZAM-41 nie jest zapisana w G.** §3 jest wnioskiem z Dodatku D i opisów; luki: czy `STOP` ma obowiązkowy parametr; czy `TABLICA OKTALNA` ma `*` (D bez, rozdz. 06 z `*`); ile wierszy zajmuje `TEKST WIERSZY` z końcowym `:` (D pokazuje `:` jako wielokropek pionowy).
2. **Def. 2 W2:** `KONIEC ROZDZIAŁU` opcjonalne czy obowiązkowe między rozdziałami (druk ma niedomknięty `[`) [W2 189, 201–202].
3. **Def. 3 W2:** czy rozdział musi mieć ≥ 1 podprogram (druk bez `[ ]`); zdroworozsądkowo nie.
4. **Def. 39 W2:** `-` czy `=` po liście wyników; czy lista argumentów dopuszcza `nazwa ( )` dla funkcji formalnych (druk pokazuje `<nazwa>`).
5. **Def. 8 W2:** glif relacji (`≥ [?]`), brak `:`/`,` w druku, brak `WROC` w gramatyce [W2 191, 133]. Rozstrzygnąć glif może obraz strony W2 191; nie sprawdzono go na skanie.
6. **Def. 5 i 22 W2:** czy `)` należy do `numer` w zdaniu; druk def. 5 go nie ma [W2 189, 194].
7. **Kolizja `x`:** jak ZAM-2 odróżniał mnożenie `x` od zmiennej `X` po usunięciu spacji ([02](02-leksyka-znaki-kody.md) §1.4)? Źródło nie mówi; w kodzie dalekopisowym znak `×` istnieje.
8. **Def. 19–20 W2:** liczba parametrów formatu `DRUKUJ` i postać indeksu w liście (brak `)`, brak przecinka) [W2 193].
9. **Def. 25 W2:** przecinek po kroku w pierwszym wierszu klamry (stray?) i zdublowany 4. wiersz [W2 194].
10. **Def. 57 W2:** brakująca kropka w drugiej alternatywie i dokładna treść warunku „≤ 10 cyfr” (przypis; nie określa, czy chodzi też o zera wiodące) [W2 198].
11. **Priorytet `-` nad `+` w ZAM-41** (`a+b-c` = `a+(b-c)`) vs jeden poziom W2: różnica wartości tylko przy nadmiarze lub zaokrągleniu; test na maszynie niemożliwy ([04](04-wyrazenia.md) §2.4b).
12. **Zasięg etykiet i unikalność** w ZAM-41 niepodane (G); parser nie powinien tego wymuszać ponad błędy 75 i 95 [G 380–381].
13. **Pusty argument W2** (`-[?]`) vs `.` w G — czy ZAM-2 w ogóle używał `.`; glif def. 16 do sprawdzenia na obrazie [W2 192].
14. **Czołówka translatora** a gramatyka programu: szczegóły rozdz. 10; tu przyjęto, że czołówka poprzedza `program_sako` i nie jest jego częścią [G 326 e)].
