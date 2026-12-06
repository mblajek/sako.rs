# 07. Wejście i wyjście

Rozdział opisuje zdania współpracy z urządzeniami znakowymi: `DRUKUJ`, `SPACJA`, `LINIA`, `STRONA`, `TEKST`, `TEKST WIERSZY`, `DRUKUJ WIERSZ`, `CZYTAJ`, `CZYTAJ WIERSZ`, `CZYTAJ OKTALNIE`, `DRUKUJ OKTALNIE` oraz format danych na taśmie. Współpraca z bębnem i taśmami magnetycznymi (`CZYTAJ Z BEBNA`, `PISZ NA BEBEN`, `OTWORZ` itd.) jest w rozdz. 09. Konwencje (dialekty, pewność, odsyłacze) są w [../README.md](README.md), identyfikatory źródeł w [../zrodla.md](zrodla.md). Odsyłacz `[G 112]` oznacza stronę **PDF** 112 źródła G. Reprezentacja liczb (całkowite, ułamkowe, oktalne) jest w [03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md), a wyrażenia (typ wyniku, konwersje) w [04-wyrazenia.md](04-wyrazenia.md). Pełna tabela kodów znaków jest w rozdz. 02 oraz w G Dodatek A (PDF 293–297); tu podano tylko to, co wpływa na wejście i wyjście.

**Główne źródła.**

- ZAM-41: G (PDF 109–139 — zdania we/wy; PDF 293–297 — Dodatek A, kody; PDF 309–313 — funkcje `SEL`, `DOL`, `ODL`, `CCC`; PDF 325–327 — Dodatek C; PDF 386–390 — Dodatek H, błędy wykonania; PDF 396–397 — Dodatek L, przyczyny zakończenia), JL (PDF 93–100 — opis zdań; PDF 144–157 — **wydruki z prawdziwej maszyny ZAM-41**), SB (PDF 10, 16, 34–42).
- ZAM-2: W2 (PDF 143–152 — rozdz. 4.4; PDF 69–93 — przykłady z wydrukami), C1 (PDF 12–15 — urządzenia; druk 69–78 w notatkach `cz1_b`, **notatki, nie pełne opracowanie**).
- M22: M22 (PDF 7, 14–15, 56–57).

**Stan wiedzy w skrócie.**

1. Zasady drukowania liczb w ZAM-41 (G 111–117) są opisane tak szczegółowo, że da się je zapisać jako algorytm (p. 8). Algorytm daje wynik zgodny ze **wszystkimi** przykładami G poza dwoma drobnymi błędami druku (p. 2.8) oraz z prawdziwymi wydrukami maszyny w JL (p. 2.9).
2. ZAM-2 drukuje inaczej: nie ma trzeciego parametru, a przekroczenie pola kończy się zatrzymaniem maszyny (p. 6).
3. SB opisuje `DRUKUJ` nieprecyzyjnie i w kilku miejscach przeczy G (znak `+` przed całkowitymi, długość pola wykładniczego) — p. 2.9.

---

## 1. Urządzenia i kody w zakresie potrzebnym do wejścia i wyjścia

### 1.1. ZAM-41: urządzenia symboliczne i kod KW6

Zdania we/wy ZAM-41 nie mają parametru wskazującego urządzenie: „Zdania wejścia-wyjścia nie posiadają parametru określającego z jakim urządzeniem zewnętrznym pracują” [G 109] [pewne]. Działają na **bieżącym urządzeniu symbolicznym**:

- wejście: urządzenie symboliczne o numerze wybranym funkcją `SEL` albo o numerze 0, jeśli `SEL` nie używano [G 109];
- wyjście: analogicznie, domyślnie zerowe symboliczne wyjście [G 109];
- „Wyniki wypisywane są zawsze w kodzie KW6”, a dane są oczekiwane w KW6 [G 109] [pewne];
- związek numerów symbolicznych z urządzeniami rzeczywistymi i **kod rzeczywisty** danych lub wyników określa czołówka systemu; system przekodowuje dane na KW6 (wyniki z KW6) [G 109] [pewne];
- „W ten sposób program napisany w języku SAKO jest niezależny od urządzeń zewnętrznych” [G 109].

**Funkcje wyboru urządzenia** (szczegóły w rozdz. 04, 10):

| Funkcja | Działanie | Źródło |
|---|---|---|
| `SEL(n)` | `0 ≤ n ≤ 15`: wybiera urządzenie **wejściowe** `n` dla zdań czytania; `16 ≤ n ≤ 31`: wybiera urządzenie **wyjściowe** `n−16` dla zdań drukowania i pisania tekstów. Wartość: numer poprzednio wybranego wejścia albo numer poprzedniego wyjścia zwiększony o 16. | [G 311–312] [pewne] |
| `DOL(n, *A)` | wprowadza do pamięci definicję (dekoder i podprogram) urządzenia `n` (wejście 0–15, wyjście 16–31 → `n−16`) w polu `A` (do ok. 300 słów); wartość: adres pierwszego wolnego miejsca. Zbędna, gdy używa się tylko urządzeń o numerze 0. | [G 310–311] [pewne] |
| `ODL(n)` | odłącza urządzenie (numer wyjścia zwiększony o 16); musi być wywołana formułą operacyjną `( ) = ODL (2)`. | [G 312] [pewne] |
| `CCC(...)` | czyta jedną liczbę całkowitą z bieżącego wejścia (p. 4.7). | [G 313] |

Błędny numer w `SEL`, `DOL`, `ODL` (poza 0–31) kończy program: błędy `SE`, `DL`, `OD`, przyczyna zakończenia 62 [G 388–389]. Przyczyny 507–510 i 517–520 dotyczą braku dekodera lub nieudanego `DOL` [G 396–397].

**Kod KW6** (G Dodatek A, [G 293–297]) ma 64 znaki o kodach 0–63. Pełna tabela jest w rozdz. 02; dla we/wy istotne są:

| Kod | Znak (nazwa) | Uwagi dla we/wy |
|---|---|---|
| 0 | NUL (NU) | nieistotny (kol. I = N) |
| 1 | SP | spacja; **nieistotna** dla translatora, ale w danych i tekstach jest znakiem |
| 21–46 | `A`–`Z` | litery; **brak małych liter i polskich znaków** (polskie litery tylko jako `litera ◊` na wydruku DDW2) |
| 48–57 | `0`–`9` | `0` = 48, `1` = 49, … `9` = 57 |
| 58 | LF = **NL** (nowa linia) | G nazywa go NL; na wyjściu zamienia się w `CR,LF` na wszystkich opisanych urządzeniach wyjściowych |
| 59 | `◊` (N6) | mnożenie; w DDW2 służy do polskich liter |
| 60 | FF | „nowa strona”; na wydruku DW1/DW2/DW2B jako FF, na wyjściu M-2 jako `CR,LF` |
| 62 | CR | powrót karetki; na wyjściu jako CR |
| 63 | DEL | nieistotny |

Kolumna „I” tabeli określa, jak translator traktuje znak: `I` istotny, `N` **nieistotny (translator go pomija)**, `ND` niedozwolony w zdaniach (tylko `;`), `1`/`2` para znaków istotnych równoważnych [G 296] [pewne]. Pojęcie „znaków nieistotnych” jest ważne dla `TEKST` (p. 3.4). Nieistotne są: NUL, SP, `<` (16), ESC, SO, SI, FF, CS, CR, DEL (kol. I = N w [G 293–295]); LF ma w tabeli I = I.

**Dekodery** (kolumny M-2, FERRANTI, DW1, DW2, DW2B w Dodatku A): `DM2C` i `DFE6` — z taśmy M-2 / Ferranti na KW6 (wejście), `DM2P` i `D6FE` — z KW6 na te kody (wyjście), `DDW1`, `DDW2`, `DDW2B` — wypisywanie na drukarkę wierszową [G 296–297]. `DDW2` drukuje pojedyncze znaki jak `DDW1`, ale `;` jako `Ą`, a `?` jako SP; sekwencje `litera ◊` drukuje jako jedną polską literę (`A ◊` → `Ą`, `Z ◊` → `Ź` itd.) [G 295, 297] [pewne]. Tych przekodowań **nie** trzeba odtwarzać, jeśli interpreter pracuje na znakach Unicode; wystarczy zasada: wynik to ciąg kodów KW6, a NL → koniec wiersza.

**Przykład czołówki** z programów JL i SB: `WYJSCIE:O=PDW(DW,DDW1)` [SB 16; JL 106] — wyjście symboliczne 0 związane z urządzeniem `PDW` z dekoderem `DDW1` [wniosek]; szczegóły czołówki w rozdz. 10.

### 1.2. Urządzenia fizyczne (opis z podręczników)

- **Dalekopis** [SB 10; C1 13–14; M22 7]: klawiatura jak maszyna do pisania, która jednocześnie dziurkuje taśmę papierową; wprowadzoną do dalekopisu taśmę drukuje on automatycznie. Służy do przygotowania programu i danych oraz do odczytania wyników wydziurkowanych przez perforator. C1: dalekopis drukuje ok. 7 znaków/s [C1 15] [jedno źródło].
- **Czytnik taśmy**: taśma przesuwa się przez czytnik, dziurki odsłaniają fotokomórki; ok. 400 znaków/s [C1 14; SB 10] [jedno źródło dla liczby]. Czytanie programu kończy się na słowie `KONIEC` [SB 16]; dane leżą dalej na tej samej taśmie [SB 34–35] (rozdz. 10).
- **Dziurkarka (perforator)**: wyniki wydziurkowane na taśmie; ok. 30 znaków/s [C1 15]. Taśmę można potem wprowadzić jako dane [C1 15] [jedno źródło].
- **Drukarka wierszowa**: SB: „Odpowiedź maszyna wydaje za pomocą drukarki wierszowej, która bezpośrednio drukuje wyniki. Zamiast drukarki wierszowej możemy użyć również perforatora” [SB 10]. KO: drukarki DW-2 i DW-2E drukują do 120 znaków w wierszu, 6 lub 8 wierszy na cal [KO 24]; typowo 66 lub 72 wiersze na stronie [KO 234].
- Zdanie `STRONA` „w szczególnym przypadku gdy dane wyjście symboliczne jest związane z drukarką wierszową” przechodzi na następną stronę arkusza [G 122]. JL: na stronie mieści się 66 wierszy, a działanie `STRONA` zależy od ustawienia początku strony przez operatora [JL 99].

### 1.3. Długość wiersza

- ZAM-41: wiersz **źródłowy** (program i dane czytane przez translator) ma co najwyżej 120 znaków (błąd translatora nr 1) [G 378]. JL: „Długość wiersza [CZYTAJ WIERSZ] nie powinna być większa niż 120 znaków ze względu na możliwości drukarki”, a przy dłuższym drukarka sama przenosi resztę do następnego wiersza [JL 94] [jedno źródło]. G nie opisuje automatycznego łamania wydruku; zdanie `DRUKUJ` nie kontroluje długości wiersza [wniosek].
- ZAM-2: pojemność wiersza wydruku **69 znaków**; „dane zapisane rozkazami DRUKUJ, TEKST i SPACJA” nie mogą jej przekroczyć [W2 147–148, 152; C1 notatki cz1_b, s. 78/74] [pewne]. Nowy wiersz wyłącznie przez `LINIA` [W2 152].

### 1.4. ZAM-2: taśma pięciokanałowa i kod dalekopisowy

- Nośnikiem jest pięciokanałowa taśma dziurkowana (telegraficzna): 2⁵ = 32 kombinacje [C1 12]. Każda kombinacja oznacza literę lub cyfrę zależnie od ostatnio zapisanego znaku „Litery” (kod 27) lub „Cyfry” (kod 0) [C1 13–14].
- Tablica 1 [C1 13]: m.in. `LINIA` = 13, SP = 14, `P.K.` (powrót karetki) = 30, 31 = `*/BŁĄD/`; cyfry nie leżą pod kodami równymi swojej wartości (`0` pod 16, `9` pod 25). Pełna tablica — rozdz. 02.
- Koniec wiersza w ZAM-2 to **CR (P.K.)**, a w ZAM-41 **LF**; „różnica ta jest istotna tylko przy liczeniu wierszy będących parametrami tekstowymi zdań TEKST i TEKST WIERSZY” [G 326, Dodatek C f)] [pewne]. Dane programu ZAM-2 były czytane w kodzie FERRANTI, w SO141 w KW6; programy analizujące teksty (`CZYTAJ WIERSZ`) trzeba przerobić [G 326, Dodatek C b)] [pewne].
- `CZYTAJ WIERSZ` w ZAM-2: znaki poprzedzone symbolem „Litery” aż do następnego „Cyfry” dostają w trakcie czytania dodatkową jedynkę na 12. pozycji słowa; wartość znaku to jego kod z tablicy 1 [W2 145–146; C1 notatki cz1_b, s. 75–76/71–72] [pewne]. Przykład W2: wartość 51 w `GDY W(I)=51` testuje znak z kodem dalekopisowym [W2 66].

---

## 2. `DRUKUJ`

### 2.1. Postać ogólna i lista

```
DRUKUJ (a1 [,a2 [,a3]]) : b1, b2,...,bn
```

`a1`, `a2`, `a3` — wyrażenia arytmetyczne **całkowite** („parametry drukowania”), `b1…bn` — wyrażenia arytmetyczne, których wartości się drukuje [G 110] [pewne]. Listę można przenosić (rozdz. 02).

**Równoważność listy** [G 110] [pewne]: zdanie z listą `b1…bn` „jest równoważne (co do znaczenia) ciągowi zdań DRUKUJ”, z których każde ma te same parametry i jedno wyrażenie. Konsekwencje: wyrażenia liczone w kolejności listy; **między wydrukami nie ma separatora ani spacji** (każda liczba ma własne pole); parametry `a1…a3` mogą być zmiennymi i wyrażeniami (`DRUKUJ (A) : 5+B`, `DRUKUJ (I+1,J) : A,B (3)`) i obliczane są przy wykonaniu [G 112, 115].

Znaczenie zależy od **liczby parametrów** [G 111]:

| Parametry | Nazwa | Typ wyrażenia `b` |
|---|---|---|
| `(a1)` | drukowanie całkowite | **musi** być całkowite |
| `(a1,a2)` | drukowanie ułamkowe stałoprzecinkowe | ułamkowe; całkowite jest sprowadzane do ułamkowego |
| `(a1,a2,a3)` | drukowanie zmiennoprzecinkowe | jak wyżej |

**Separator parametrów.** G pisze `(a1,a2)`. SB i JL piszą `(m.n)` z kropką: `DRUKUJ (5.2) : Y` [SB 16], `DRUKUJ (3.4,5):Y` [SB 38]. JL podaje obie formy jako równorzędne: „DRUKUJ (I, J) : lista / DRUKUJ (I. J) : lista — rozkazy równorzędne” [JL 95] [pewne]; programy JL używają obu: `drukuj(4.5):z` i `drukuj(5,3):zb(j)` [JL 106, 155]. Kropka w nawiasie to więc separator, nie liczba ułamkowa. W ZAM-2 kropka jest jedyną formą w przykładach [W2 70–93].

Przy trzech parametrach źródła zapisują to różnie:

| Postać | Źródło |
|---|---|
| `(a1,a2,a3)` | G |
| `(3.4,5)`: kropka między pierwszym a drugim, przecinek przed trzecim | SB 38 |
| `(3,4.5)` lub `(3.4.5)` | nieświadczone w żadnym źródle |

Równoważność kropki i przecinka JL stwierdza tylko dla separatora między pierwszym a drugim parametrem. Interpreter przyjmuje w każdej pozycji kropkę albo przecinek [wniosek]; każda postać ze źródeł mieści się w tej regule. Jako postać kanoniczną (własne przykłady, przyszły standard formatowania kodu) przyjmujemy `(X.Y)` i `(X.Y,Z)`.

W wyrażeniach `a1` i `a2` obowiązują zwykłe reguły całkowitych wyrażeń; przykłady błędne: `DRUKUJ (D) : 4` przy `D` ułamkowym i `DRUKUJ (A,2) : 3.45` przy `A` ułamkowym [G 112, 115] [pewne]. Przykład błędny: `DRUKUJ (5) : A` przy `A` ułamkowym (`A = 4321`) — wyrażenie `b1` ma być całkowite [G 112]; poprawnie `DRUKUJ (5) : 4321`.

### 2.2. Drukowanie całkowite `DRUKUJ (a1) : b1`

Dosłownie [G 111]:

> „Liczba drukowana ma zająć na arkuszu wydawniczym a1+1 miejsc; a1 pozycji zajmie bezwzględna wartość liczby oraz jedną pozycję rezerwuje się na znak. Znak wypisuje się bezpośrednio przed pierwszą cyfrą znaczącą. Pisze się -(minus) dla liczb ujemnych i spację (odstęp) zamiast znaku + dla liczb dodatnich. Miejsca cyfr nieznaczących uzupełnia się z przodu liczby (przed znakiem) spacjami.”

> „Znak wyrażenia a1 jest nieistotny a bezwzględna wartość powinna mieścić się w przedziale od 1 do 50; dla a1 większych od 50 przyjmuje się, że a1 jest równe 50.”

> „Jeżeli liczba drukowana nie mieści się w przedziale zadanym przez wartość a1, to mimo wszystko liczba jest drukowana i drukuje się ją w minimalnej ilości potrzebnych pozycji. Fakt powyższy można wykorzystać żądając celowo zbyt małej ilości miejsc na wydrukowanie liczby, aby niezależnie od jej wielkości pozycje dla cyfr nieznaczących nie były rezerwowane.”

Reguły [pewne, G 111–112; JL 95; ZAM-2 podobnie W2 148]:

1. Pole ma szerokość `n+1`, gdzie `n = min(|a1|, 50)`.
2. Wydruk to `znak` + cyfry bez zer wiodących, dosunięte do **prawej** krawędzi pola; z lewej spacje.
3. Znak: `-` dla ujemnej, **spacja** dla dodatniej. **Plus nie jest drukowany** [G 111; JL 95: „Rozkaz ten nie powoduje wydruku znaku +, lecz rezerwuje dla niego jedno miejsce”].
4. Gdy liczba ma więcej niż `n` cyfr, drukuje się ją „w minimalnej ilości potrzebnych pozycji”. Przykład `DRUKUJ (1) : 125` daje `␣125`, czyli **znak (spacja) jest zachowany**, a pole się rozszerza [G 112: wydruk `-4␣125␣3456-1234`] [pewne z przykładu].
5. `a1 = 0` jest poza zakresem 1–50 (zachowanie nieopisane, p. 9).
6. Przepełnienie przy obliczaniu `b1` (np. `8000 000 + 7000 000` poza zakresem całkowitych) ustawia wskaźnik nadmiaru stałoprzecinkowego, a „drukowany wynik będzie błędny” [G 113] (rozdz. 03, p. 7.1). Spacja w `8000 000` jest nieistotna (liczba 8 000 000).
7. Wartość zero: G nie opisuje jej wprost; z reguły 2 wynika jedna cyfra `0`, np. `␣␣␣0` dla `a1 = 3`, sprzeciwu nie ma [wniosek]. W ZAM-2 W2 mówi „piszemy 0 lub -0 w zależności od znaku” [W2 148].

### 2.3. Drukowanie ułamkowe stałoprzecinkowe `DRUKUJ (a1,a2) : b1`

Dosłownie [G 113–114]:

> „Wyrażenie arytmetyczne całkowite a1 oznacza ilość rezerwowanych pozycji arkusza wydawniczego na część całkowitą liczby drukowanej a wyrażenie arytmetyczne całkowite a2 oznacza ilość cyfr części ułamkowej. Bezpośrednio przed liczbą wypisywany jest znak liczby: - dla liczb ujemnych i + dla liczb dodatnich. Część całkowita liczby jest oddzielona kropką od części ułamkowej; przed wydrukowaniem liczby następuje zaokrąglenie. Jeżeli żąda się zera cyfr części ułamkowej (wypisywanie z dokładnością do części całkowitej) to kropka nie jest pisana i liczba zajmie na arkuszu wydawniczym a1 + 1 pozycji; w pozostałych przypadkach liczba zajmie a1 + a2 + 2 miejsca.”

> „Zera nieznaczące w części całkowitej zastępowane są spacjami, z tym że jeżeli część całkowita jest zerem to jedno zero jest pisane. W przypadku gdy a1 jest zerem to znak liczby występuje tuż przed kropką. Przypadek gdy a1 i a2 są jednocześnie zerami jest niedozwolony, każda z wartości a1 i a2 może przyjmować wartości od zera do 50, jednakże sensownych cyfr znaczących w liczbie ułamkowej jest 12.”

Reguły [pewne, G 113–115; potwierdzone wydrukami JL 148]:

1. Szerokość pola: `a1 + a2 + 2` (znak + `a1` cyfr + kropka + `a2` cyfr) albo `a1 + 1` przy `a2 = 0` (znak + `a1` cyfr, **bez kropki**).
2. Znak jest **zawsze** drukowany: `+` lub `-`. Przykład: `7` → `+7.00` [G 114].
3. Część całkowita bez zer wiodących; jeśli jest zerem i `a1 ≥ 1`, drukuje się jedną cyfrę `0` (`+0.00`). Spacje wypełniają początek pola **przed znakiem** (znak przylega do pierwszej cyfry).
4. `a1 = 0`: znak tuż przed kropką, bez cyfry całkowitej (`+.020`) [G 114]. (Przykład druku ma o jedną spację za dużo, p. 2.8.)
5. Zaokrąglenie do `a2` miejsc następuje **przed** wydrukiem; przykłady: `24.789 → 24.79`, `3.15 → 3.2` (a2 = 1), `24.789 → 25` (a2 = 0), `9.995 → 10.00` (a2 = 2) [G 114–115]. Tryb zaokrąglania — p. 8.3.
6. Całkowite `b1` sprowadza się do ułamkowego: `DRUKUJ (3,2) : 7` → `␣␣+7.00` [G 114] (zob. też rozdz. 04, konwersje).
7. **Nie mieści się w `a1`** (część całkowita po zaokrągleniu ma więcej niż `a1` cyfr): „liczba jest wypisywana w postaci ułamkowej zmiennoprzecinkowej, przy niezmienionych a1 i a2 rezerwuje się dodatkowo 4 pozycje na wykładnik” [G 114] — przykłady: `DRUKUJ (1,2) : 23.7` → `+2.37E+1␣`; `DRUKUJ (1,2) : 9.995` „jak wyżej, gdyż po zaokrągleniu argument równy będzie 10.00” [G 115]. Format wykładnika i dobór potęgi — p. 2.4.
8. Gdy liczba jest za mała (np. `0.002` przy `a2 = 2`), **nie** przechodzi na postać wykładniczą: drukuje się `+0.00` [G 114].

### 2.4. Drukowanie zmiennoprzecinkowe `DRUKUJ (a1,a2,a3) : b1`

Dosłownie [G 115–116]:

> „Znaczenie parametrów a1 i a2 jest takie same jak przy drukowaniu stałoprzecinkowym. Sam fakt wystąpienia wyrażenia arytmetycznego całkowitego a3 określającego ilość cyfr znaczących liczby drukowanej, powoduje zarezerwowanie po liczbie, czterech dodatkowych pozycji dla wykładnika dziesiętnego. Zatem liczba drukowana zajmie: a1 + a2 + 2 + 4 [przy a2 ≠ 0] lub a1 + 1 + 4 (przy a2 = 0) pozycji.”

> „Wartość wyrażenia a3 powinna spełniać nierówności: 0 ≤ a3 ≤ a1 + a2 ; a3 ≤ 12” (w druku znaki `≤` wytarte, [G 116] [?]).

> „Przez pojęcie «cyfry znaczące» będziemy rozumieli wszystkie cyfry liczby poczynając od pierwszej cyfry nie będącej zerem, wszystkie zera przed pierwszą cyfrą niezerową niezależnie od położenia kropki będziemy uważać za nieznaczące.”

Trzy przypadki [G 116]:

1. liczba **zbyt duża** na obszar `a1`/`a2`: „dzielona przez minimalną potęgę dziesięciu taką, aby mogła się zmieścić w wyznaczonym przedziale i wypisywana jest w formie takiej, jak liczba ułamkowa stałoprzecinkowa a po liczbie wypisany jest wykładnik dziesiętny dodatni”;
2. liczba **zbyt mała**, aby bez zmian wydrukować `a3` cyfr znaczących: „mnożona przez minimalną potęgę dziesięciu taką, aby posiadała a3 cyfr znaczących” i wypisana z wykładnikiem ujemnym;
3. liczba spełniająca warunki (mieści się i ma co najmniej `a3` cyfr znaczących „lub jest zerem”): „wypisywana bez zmian a po liczbie drukowane są cztery spacje”.

**Wykładnik** [G 116]: „zaczyna się literą E, po której następuje znak wykładnika (+ lub -) oraz jedna lub dwie cyfry wykładnika. W jednocyfrowym wykładniku po cyfrze występuje spacja.” Pole wykładnika ma więc zawsze **4 znaki**: `E+2␣`, `E-1␣`, `E+12`, `E-12`. [pewne]

Wnioski z przykładów [G 117; JL 97, 148, 155–157], pozwalające dokładnie opisać przypadki 1–2 [wniosek, zgodny z wszystkimi 9 przykładami z G/JL]:

- „Zmieścić się w przedziale” znaczy: po zaokrągleniu do `a2` miejsc część całkowita ma co najwyżej `a1` cyfr. Wtedy **mantysa ma `a1` cyfr całkowitych**: `12345.67` przy `(3,2,4)` → `123.46E+2`, a nie `1.23E+4`.
- „Cyfry znaczące” liczy się w wydrukowanej mantysie (cyfry całkowite + `a2` ułamkowych): `0.12` ma 2 cyfry znaczące, `1.00` ma 3, `12.00` ma 4. Liczba za mała ma po zaokrągleniu mniej niż `a3` cyfr znaczących; mnoży się ją przez minimalne `10^k` (k ≥ 1), aż drukowana mantysa będzie miała ≥ `a3` cyfr znaczących: `0.1234567` przy `(3,2,4)` → `12.35E-2` (k = 2), `1` → `10.00E-1` (k = 1).
- Dla `a3 = 0` przypadek 2 nie zachodzi (warunek „co najmniej 0 cyfr” zawsze spełniony): `0.002` przy `(3,2,0)` → `+0.00` i cztery spacje [G 117].

### 2.5. Błędy użycia `DRUKUJ` ze zbyt małą liczbą miejsc na cyfry znaczące

G wymienia jako błędne [G 117]: `DRUKUJ (4,2,7) : 4321` („7 jest większe od 4+2”) i `DRUKUJ (4,2,-1) : 4321` („ilość cyfr znaczących mniejsza od zera”). Co robi maszyna — G nie mówi (p. 9). Nie znaleziono dla nich błędu w Dodatku H (G 386–390); najbliższy to `PC` (p. 5).

### 2.6. Odstępy, nowa linia, położenie

- Każdy `DRUKUJ` pisze **od miejsca, w którym skończył się poprzedni wydruk**, w tej samej linii: „Jeżeli maszyna w swej pracy natrafia kilka razy na rozkazy DRUKUJ, to odpowiednie liczby będą drukowane jedna za drugą, w tym samym wierszu” [SB 38]; „Drukowanie zacznie się od następnego miejsca, na którym skończył się poprzedni wydruk” [SB 37] [pewne; zgodnie z W2 152 i przykładami G].
- Odstęp między liczbami robi się wyłącznie zdaniem `SPACJA` albo większym polem (`a1` większe niż cyfr w liczbie).
- Przejście do nowej linii: wyłącznie `LINIA` (p. 3.2); `DRUKUJ` nie dopisuje końca linii.
- Oba pierwsze wydruki w przykładzie G `DRUKUJ (4) : 5,17,-241,-4321,100` stoją obok siebie bez separatora [G 112].

### 2.7. Skala (ZAM-2) a format `(m.n)`

W ZAM-2 liczby ułamkowe są stałoprzecinkowe ze skalą z ostatniego `USTAW SKALE`; „Skala drukowanych liczb ułamkowych jest zgodna z ostatnio wykonanym rozkazem USTAW SKALE” [W2 148] [pewne]. W praktyce autorzy dobierają format do skali tak, by pola wystarczyły: skala dziesiętna `N` daje `N` cyfr przed kropką, a liczba jawna ma co najwyżej 10 cyfr [C1 30]. Przykład W2 (tablicowanie `SI(X)`, PDF 83–85):

```
CALKOWITE: N, I, L, M
...
USTAW SKALE DZIESIETNIE: N
L = N + 2
M = 9 - N
DRUKUJ(L.M): KROK
...
DRUKUJ(2.M): DOKLADNOSC
...
DRUKUJ(10): I
DRUKUJ(L.M): X, R
```

Tu `L` i `M` są obliczane z `N` (dane: skala), czyli `L + M = 11`: dla `N = 2` format `(4.7)`, wydruk ma 7 cyfr po kropce (`+0.1000000`, `+0.0999445`) [W2 85, wydruk]. Parametry formatu są więc w ZAM-2 **zmiennymi całkowitymi** (potwierdza reguła „I, J — zmienne całkowite lub liczby całkowite” [W2 147]). Szczegółowy wydruk jest w p. 7.9. W ZAM-41 skala nie występuje (rozdz. 03, p. 9).

### 2.8. Błędy druku w przykładach G (dla testów)

Dwie rozbieżności między regułą a przykładem w G wymagają decyzji (szczegóły i obrazy sprawdzone):

1. **`DRUKUJ (4) : 5,17,-241,-4321,100`** [G 112]. **Rozwiązanie:** `,-` na końcu wiersza to znak przeniesienia zdania [02 §2], a nie minus, więc lista to `5,17,-241,4321,100` i druk jest zgodny z regułą. Pierwotna analiza (poniżej) zakładała `-4321`. Lista w programie, z łamaniem wiersza: `-241,-` / `4321,100`, a wydruk w druku to
   `␣␣␣␣5␣␣␣17␣-241␣4321␣␣100`. Wg reguły przed `4321` powinien stać `-`, więc oczekiwany wydruk to `␣␣␣␣5␣␣␣17␣-241-4321␣␣100`. Obraz strony potwierdza odczyt (spacja zamiast minusa). Pozostałe wydruki tej strony (np. `-4␣125␣3456-1234`) zgadzają się z regułą. [sprzeczność, najpewniej błąd autora].
2. **`DRUKUJ (0,3) : 0.02`** [G 114]: druk podaje `␣␣+.020` (jedna spacja widoczna jako `␣` i jedna zwykła); wg reguły pole ma `0 + 3 + 2 = 5` znaków, czyli `+.020`. Obraz pokazuje jedną spację przed znakiem. [sprzeczność o 1 spację]. Pozostałe przykłady tej strony (a1 ≥ 1) zgadzają się z regułą co do znaku, i szerokości pola (np. `(20,1) : -3.15` → 19 spacji + `-3.2`, razem 23 = 20+1+2).

### 2.9. Porównanie G ↔ SB ↔ JL (wydruki)

| Cecha | G | SB | JL |
|---|---|---|---|
| Całkowite: znak dodatniej | spacja [G 111] | `+127` (przykład `N = +127`) [SB 41–42] | spacja: „Rozkaz ten nie powoduje wydruku znaku +” [JL 95]; wydruki: `0`, `22`, `366` bez plusa [JL 144] |
| Całkowite: pole | `a1+1` [G 111] | „3 cyfry + znak = 4 miejsca” [SB 37] | `a1` + 1 na znak [JL 95] |
| Ułamkowe: pole | `a1+a2+2` [G 113] | `5+2+1+1 = 9` [SB 16] | `1+I+1+J` [JL 96] |
| Nie mieści się: postać | stała → zmiennoprzecinkowa; `+4` pozycje [G 114] | „znak, ułamek dziesiętny, E, znak, liczba całkowita, dwie spacje”; zajmuje „sumę dwóch pierwszych parametrów + 8” (`3+4+8 = 15`) [SB 38] | „w zmiennym przecinku” [JL 96]; wydruki `+19999839.700E+1` [JL 148] |

- **Znak plus przed całkowitą** [sprzeczność SB ↔ G, JL]: G i JL mówią wprost i wydruki JL to potwierdzają; przykład SB (`N = +127`) to najpewniej nieścisłość podręcznika początkującego. Przyjmować G.
- **Pole wykładnika** [sprzeczność SB ↔ G]: G ma `a1+a2+2+4` (cztery pozycje na `E±dd` lub `E±d␣`); SB podaje `+8`, a „dwie spacje” po wykładniku. Wydruki JL (p. 7.4) zgadzają się z G: `+19999839.700E+1` ma 13 + 3 znaki (potem 1 spacja do 4 pól), co przy `(8.3)` daje 13 + 4 = 17, a nie 8 + 3 + 8 = 19. Przyjmować G.
- **JL** (rysunek tabulogramu) rysuje `22.53` przy `(3.4)` jako `+22.53` z dwiema pustymi komórkami po prawej, a nie `+22.5300`; to schematyczny rysunek, nie wydruk [JL 96] — ignorować, G i wydruki JL pokazują zera końcowe.
- SB pisze „znak, 5 cyfr przed kropką, kropka, 2 cyfry po kropce” i „zera na początku liczby zostają zastąpione spacjami” [SB 16], co zgadza się z G.

---

## 3. `SPACJA`, `LINIA`, `STRONA`, `TEKST`, `TEKST WIERSZY`, `DRUKUJ WIERSZ`

### 3.1. `SPACJA`

```
SPACJ { A } [:] [w]
      { I }
```

`w` — wyrażenie arytmetyczne całkowite; dwukropek nieistotny. Zwroty `SPACJA` i `SPACJI` są równoważne [G 118] [pewne].

- Wypisuje ciąg spacji; ich liczba to **wartość bezwzględna** `w` [G 118].
- Brak `w` równa się `SPACJI : 1` [G 118]. `SPACJA : 0` to zdanie puste [G 118].
- Argument ułamkowy jest błędny: `SPACJA A` przy `A` ułamkowym [G 119].
- Przykład ze zmienną: `I = 4`, `SPACJI I+2` (6 spacji), `SPACJI -I` (4 spacje) [G 118–119].

ZAM-2: `SPACJA I`, `I` — liczba naturalna lub zmienna całkowita o wartości naturalnej; `SPACJA` = `SPACJA 1` [W2 151] [pewne]. JL: `SPACJA n`, `n > 0`; `SPACJA 1` można zastąpić `SPACJA`; w miejscu `n` może stać zmienna całkowita dodatnia [JL 97–98].

### 3.2. `LINIA`

```
LINI { A } [:] [w]
     { I }
```

[G 120] [pewne]:

- „wypisanie ciągu znaków NL (przejście do początku nowej linii) na bieżące symboliczne wyjście. Ilość wypisywanych znaków NL jest równa bezwzględnej wartości wyrażenia arytmetycznego całkowitego w.”
- Brak `w` = jedna linia. `LINIA` i `LINII` równoważne.
- **`LINIA 0`**: „wypisywany jest tzw. znak powrotu karetki (CR), bez przejścia do nowej linii i pozwala na ponowne pisanie w tym samym wierszu (na nakładanie tekstów na siebie)” [G 120].
- `LINIA n` z `n > 1` wypisuje `n` znaków NL, więc `LINIA 2` zostawia **jeden pusty wiersz**: „Oznacza to, że wydruk ma się rozpocząć od nowej drugiej linii (jedna linia będzie pusta)” [M22 14] oraz „LINIA 2 ... (jeden wiersz zostanie opuszczony)” [SB 41]. ZAM-2: „LINIA I ... zostawia I−1 wierszy wolnych” [W2 151; C1 notatki cz1_b].
- Argument ułamkowy błędny (`LINIA : A1`) [G 121].

Przykład z wydrukiem [G 121]:

```
LINIA
DRUKUJ (1) : 1234
LINIA
DRUKUJ (1) : 12345
DRUKUJ (2) : 1
STOP NASTEPNY
KONIEC
```

daje dwa wiersze:

```
␣1234
␣12345␣␣1
```

(`␣12345` to pole `(1)` rozszerzone do 6 znaków, po nim `(2) : 1` daje pole 3-znakowe `␣␣1`.)

JL: `LINIA n`, `n ≥ 0` [JL 99]: „`LINIA 10` — drukowanie rozpoczęłoby się od 11-go wiersza”, co zgadza się z `n` znakami NL. JL, w odróżnieniu od G, mówi o „wysuwie papieru o n wierszy” i o „początku od stałego marginesu tabulogramu” [JL 99].

### 3.3. `STRONA`

`STRONA` — zdanie bezparametrowe; „powoduje wypisanie znaku nowej strony na bieżące wyjście symboliczne” [G 122] [pewne]. Znak nowej strony to FF (kod 60). Na wydruku DW1/DW2/DW2B przechodzi na następną stronę; na wyjściu M-2/FERRANTI jest zamieniany na `CR,LF` [G 295]. W ZAM-2 i w W2 zdania `STRONA` **nie ma**; w M22 `STRONA p` ustawia liczbę wierszy treści jednej strony [M22 56].

### 3.4. `TEKST`

```
TEKST [:]
t1
```

`t1` — „dowolny ciąg znaków wypisany w następnym wierszu po zwrocie TEKST. Ostatnim znakiem tekstu jest NL (nowa linia). Dwukropek jest nieistotny.” [G 123]

Dosłownie [G 123]:

> „Przy wypisywaniu pomijane są wszystkie znaki nieistotne począwszy od początku wiersza aż do pierwszego znaku istotnego i od ostatniego znaku istotnego aż do NL włącznie. Znaki nieistotne występujące między znakami istotnymi są wypisywane. Gdy wiersz t1 nie zawiera znaków istotnych to nie zostanie wypisany żaden znak. Wiersz pusty będący parametrem zdania TEKST nie jest pomijany.”

Wnioski [pewne z przykładu G 123–124]:

1. Tekst to **jeden wiersz źródła** bezpośrednio po zdaniu; zdanie `TEKST` nie wypisuje NL (ani spacji końcowych). Dwa kolejne `TEKST` dają ciągły napis w jednym wierszu wydruku.
2. Wypisywane są znaki **od pierwszego do ostatniego znaku istotnego** wiersza, razem z wewnętrznymi spacjami. „Istotność” znaku wg kolumny I tabeli KW6 (p. 1.1); w szczególności spacje na początku i końcu są pomijane.
3. Wiersz pusty (lub z samymi znakami nieistotnymi) po `TEKST` jest parametrem zdania, a nie jest pomijany; „błędne użycie”: `TEKST`, pusty wiersz, `MOWA` — `MOWA` zostanie potraktowane jako błędne zdanie [G 124].

Przykład [G 123–124]:

```
LINIA
DRUKUJ (1) : 123
TEKST
  TO␣␣JEST␣␣TE
TEKST
  KST
DRUKUJ (1) : 1234
STOP NASTEPNY
KONIEC
```

Wydruk wg G: `123TO␣␣JEST␣␣TEKST␣1234` [G 124]. **Uwaga:** przed `123` reguła `DRUKUJ (1)` daje spację znakową (`␣123`), a druk jej nie pokazuje (obraz strony potwierdza odczyt). Oczekiwany wydruk wg reguł to `␣123TO␣␣JEST␣␣TEKST␣1234` [sprzeczność reguły z przykładem, p. 9]. Część `TEKST␣1234` (spacja przed `1234` jako znak liczby) zgadza się z regułą.

ZAM-2: początek tekstu to pierwszy znak niebędący spacją, koniec — ostatni niebędący spacją; spacje wewnątrz zachowują znaczenie [W2 150] [pewne]. JL: „nie będą uwzględnione spacje przed pierwszym znakiem alfanumerycznym tekstu” [JL 98]. SB: „Wydruk tekstu nastąpi począwszy od tego miejsca, na którym zakończył się poprzedni wydruk” [SB 39].

### 3.5. `TEKST WIERSZY`

```
TEKST WIERSZY n [:]
t1
t2
:
tn
```

`n` — „liczba całkowita bez znaku” [G 125]. Dosłownie [G 125]:

> „wypisanie (na bieżące wyjście symboliczne) n wierszy tekstu, który występuje w nowej linii bezpośrednio po zwrocie TEKST WIERSZY. Wypisywane są wszystkie znaki. Wiersze puste są liczone na równi z niepustymi. Należy pamiętać, że wiersz jest kończony znakiem NL a nie CR. Zbyt mała lub zbyt duża ilość wierszy tekstu w stosunku do parametru n może prowadzić do błędów trudno wykrywalnych.”

Różnice względem `TEKST` [pewne]: wypisywane są **wszystkie** znaki wiersza (także spacje początkowe i końcowe), każdy wiersz kończy się **NL** (więc wiersze trafiają na osobne wiersze wydruku), puste wiersze są liczone.

Przykład [G 125]:

```
LINIA
TEKST WIERSZY 5
1
2
3
4
5
```

„ta kolumna liczb zostanie przepisana na urządzenie wyjściowe”: wydruk `1`, `2`, `3`, `4`, `5` w pięciu wierszach (po `LINIA` zaczynających się od nowej linii; każdy wiersz kończy NL). Drugi przykład [G 126]: `TEKST WIERSZY 4` z dwoma wierszami pustymi „też liczonymi” i wierszem `WIERSZE PUSTE NALEŻY UWZGLEDNIC`; dokładna liczba wierszy w druku jest niejednoznaczna (p. 9).

Numeracja wierszy w komunikatach translatora liczy puste wiersze tekstu (inaczej niż reszta źródła): „W tekście będącym parametrem zdania TEKST lub TEKST WIERSZY liczone są również wiersze puste” [G 377]. Błąd translatora 7: niepoprawny parametr `TEKST WIERSZY` [G 378].

ZAM-2: `n` — liczba naturalna; „uwzględnione są wszystkie pozycje danych tekstu, wliczając spacje” i „wiersze niezapisane liczą się tak samo, jak wiersze zapisane” [W2 150–151] [pewne]. JL: wydruk od marginesu stałego [JL 98].

### 3.6. `DRUKUJ WIERSZ`

```
DRUKUJ WIERSZ : a1, a2,...,an
```

`a1…an` — nazwy **bloków całkowitych** (struktur, tablic) [G 127] [pewne]. Lista równoważna ciągowi zdań z jedną nazwą [G 127].

Dosłownie [G 127]:

> „Zdanie DRUKUJ WIERSZ : a1 zakłada, że w kolejnych słowach bloku a1 (…) zapisane są liczby całkowite. Liczby te są traktowane przez zdanie DRUKUJ WIERSZ jako znaki zakodowane w KW6 i wypisywane są na bieżące wyjście symboliczne. Wypisywanie kończy się w momencie napotkania znaku NL (wartość liczbowa 58). Znak NL jest również wypisywany a brak tego znaku w wypisywanym bloku prowadzi do błędów.”

Reguły [pewne]: kody z elementów `a(0), a(1), …` w kolejności przydziału miejsc; do pierwszego NL (58) włącznie; NL jest wypisywany. Błędne [G 128]: blok ułamkowy, `*A` (gwiazdka przed nazwą), blok bez NL (`B (=I) = 48`, `DRUKUJ WIERSZ : B`). Przykład [G 127]:

```
CALKOWITE: A,I
BLOK (120) : A
   LINIA
A (=I)= 48
A (120) = 58
DRUKUJ WIERSZ : A
STOP NASTEPNY
KONIEC
```

Wg G wypisze „120 cyfr 1 oraz NL”. **Błąd w G:** kod 48 to cyfra **`0`** (`1` ma kod 49) [G 293–294], więc wydruk to 120 znaków `0` i NL [sprzeczność, p. 9]. (`A (=I) = 48` przypisuje wszystkim elementom bloku 0–120; potem `A(120) = 58`.)

ZAM-2: wypisuje wiersz od skrajnie lewej pozycji; każdy znak określają 6 najmniej znaczących bitów słowa, koniec na `P.K.` włącznie; liczba słów ≤ 69 [W2 148–149] [pewne]. JL: `DRUKUJ WIERSZ : TYT` wypisuje `OBLICZANIE MACIERZY ROWNAN.` po wcześniejszym `CZYTAJ WIERSZ : TYT` [JL 97].

---

## 4. `CZYTAJ` i przygotowanie danych

### 4.1. Postać i znaczenie

```
CZYTAJ : a1, a2,...,an
```

`ai` — nazwy zmiennych prostych albo **nazwy bloków poprzedzone gwiazdką** [G 129] [pewne]. Zdanie jest równoważne ciągowi `CZYTAJ : ai`. Dosłownie [G 129]:

> „CZYTAJ powoduje czytanie danych dziesiętnych z bieżącego symbolicznego wejścia programu. Jeżeli parametrem zdania jest zmienna prosta (lub zerowy element bloku) to zdanie powoduje przeczytanie jednej liczby i zmienna otrzyma wartość równą wartości liczby przeczytanej. Jeżeli parametrem zdania jest blok (struktura, tablica) tj. na liście znajduje się jego nazwa poprzedzona gwiazdką, to zdanie CZYTAJ spowoduje przeczytanie tylu liczb ile wynosi rozmiar bloku i nadanie wartości wszystkim zmiennym indeksowanym. Wartość otrzymuje najpierw zerowy element a następnie dalsze według kolejności przydziału miejsc dla bloku.”

> „Jeżeli zmienna (lub blok) jest całkowita, to liczba(liczby) musi być całkowita, jeżeli zmienna (blok) jest ułamkowa to liczba (liczby) może być ułamkowa lub całkowita. Liczba całkowita jest wtedy sprowadzona do postaci ułamkowej.”

Konsekwencje: liczba przeczytanych liczb = (liczba zmiennych prostych) + Σ rozmiary bloków z gwiazdką (np. `CZYTAJ : A2, * I1, * A1, I2, A3, * B` z blokami 4-elementowymi → 1 + 4 + 4 + 1 + 1 + 1 = 12 liczb; `BLOK (n)` ma `n+1` elementów, zob. rozdz. 06). Nazwa bloku **bez** gwiazdki oznacza zmienną prostą (czyli zerowy element bloku): „TU NIE PISALISMY GWIAZDKI GDYŻ Z PUNKTU WIDZENIA CZYTAJ A3 JEST ZMIENNA PROSTA” [G 131].

ZAM-2: lista; „Nienapisanie gwiazdki * przed nazwą bloku powoduje potraktowanie danej zmiennej jako symbolu pojedynczej liczby” [W2 145]; liczby mogą mieć znak `+` lub `-`; dane czytane w skali ostatniego `USTAW SKALE` (poza skalą → błąd) [W2 144–145].

### 4.2. Format danych

[G 130] [pewne], dosłownie:

> „Kolejność danych wejściowych przygotowanych do czytania z odpowiedniego urządzenia wejściowego musi być taka sama jak kolejność wykonywania się zdań CZYTAJ odnoszących się do tego urządzenia. Każda liczba przewidziana jako wartość zmiennej prostej musi występować w oddzielnym wierszu, zaś dane nadające wartości elementom bloku muszą zaczynać się od nowego wiersza i mogą być rozdzielone spacjami.”

> „Po danych stanowiących blok (w CZYTAJ wystąpiła gwiazdka przed nazwą) musi wystąpić w oddzielnym wierszu gwiazdka, niezależnie od ilości elementów w bloku. Ilość liczb stanowiących dane dla bloku musi być dokładnie równa rozmiarowi bloku.”

> „Wśród danych liczbowych mogą występować takie same komentarze, jak w zdaniu TABLICA; również separatorami liczb mogą być spacje, stąd też spacja nie może wystąpić między cyframi liczby ani też między znakiem i liczbą. Postać samych liczb jest zgodna z definicjami podanymi w paragrafach: «liczba ułamkowa» i «liczba całkowita».”

Zebrane reguły:

| Element | Reguła | Źródło |
|---|---|---|
| Kolejność | dane w kolejności wykonywania `CZYTAJ` dla danego urządzenia; zmienne dostają wartości **w kolejności czytania, nie wg komentarzy** | [G 130–131] [pewne] |
| Zmienna prosta | liczba w osobnym wierszu; po liczbie reszta wiersza jest pomijana | [G 130, 132] |
| Blok | dane od nowego wiersza, liczby rozdzielone spacjami lub NL; po ostatniej liczbie **osobny wiersz z `*`**, także dla bloku jednoelementowego | [G 130–131] |
| Liczba liczb | dokładnie rozmiar bloku (inaczej błąd `IL`) | [G 130, 388] |
| Komentarz | jak w `TABLICA`: zaczyna się od **dowolnej litery**, może zawierać dowolne znaki oprócz `=`, `:` i NL; każdy z tych trzech znaków kończy komentarz | [G 72–73 (TABLICA); G 130] [pewne] |
| Separator | spacja albo NL; spacja nie może być wewnątrz liczby ani między znakiem a liczbą (w programie byłaby nieistotna) | [G 130] [pewne] |
| Postać liczby | całkowita: ciąg cyfr, opcjonalny znak, bez kropki; ułamkowa: z kropką, opcjonalnie wykładnik `E…` (np. `-7.2E-4`) | [G 22–25 → rozdz. 03; G 131] |
| Konwersja | zmienna całkowita wymaga liczby całkowitej; ułamkowa przyjmuje oba typy (całkowita → ułamkowa, np. `B = 12` daje `12.`) | [G 129, 131] [pewne] |

Wnioski o rozpoznawaniu liczby [wniosek]: skoro komentarz zaczyna się od litery, a liczba od znaku lub cyfry (lub kropki), to `E` w wykładniku nie jest początkiem komentarza (`C : -7.2E-4` — komentarz `C` kończy `:`; liczba `-7.2E-4`). G nie opisuje, co kończy token liczby (spacja, NL); dla funkcji `CCC` G mówi: „W trakcie czytania pomijane są wszystkie znaki występujące przed liczbą i nie należące do liczby; czytanie kończy się na pierwszym napotkanym znaku nie należącym do liczby. Ponadto pomijane są ciągi znaków zaczynające się od dwukropka (:) i kończące się znakiem LP [?] włącznie” [G 313] — reguła **innej funkcji**, możliwa analogia [wniosek].

JL: „Dane muszą rozpoczynać się od znaku cyfr!” (podkreślone) [JL 93] — dotyczy znaku cyfry w kodzie ZAM-2/telegraficznym; dla ZAM-41 nieistotne. JL: elementy bloku w kolumnie lub w wierszu, rozdzielone co najmniej jedną spacją lub nową linią, koniec gwiazdką w nowym wierszu, „Po gwiazdce (\*) perforujemy jeszcze znak linii” [JL 94] [pewne]; „Rozkaz CZYTAJ pomija dowolne teksty umieszczone pomiędzy danymi” [JL 94].

SB: dane po słowie `DANE` w programie; „liczby (bez komentarzy) napisane na taśmie zostaną przeczytane”; komentarz (`A=`, `C=`) nie odgrywa roli, tylko kolejność [SB 34–35]; całkowite dane (bez kropki) wymagają zmiennych całkowitych [SB 36] [pewne].

### 4.3. Przykłady danych z G (z wynikiem)

**Przykład 1** [G 130]:

```
LINIA
CZYTAJ: A,B,C
DRUKUJ  3,3  : A,B,C
STOP NASTEPNY
KONIEC
```

```
DANE PROGRAMU:                to jest komentarz
   A = 1.7
   14
   C : -7.2E-4
```

(w druku brak nawiasów w `DRUKUJ  3,3 :`, prawdopodobnie `DRUKUJ (3,3)`; napis po prawej `A = i C : też są komentarzami` to objaśnienie). Wynik: `A = 1.7`, `B = 14.` (całkowita 14 → ułamkowa), `C = -7.2E-4`. „Czytane są wartości zmiennych prostych, stąd dane muszą być napisane w «słupku»” [G 130].

**Przykład 2** [G 131]:

```
CALKOWITE : I1,I2
BLOK (3) : A1,I1,A3
BLOK (0) : B
CZYTAJ : A2, * I1, * A1, I2, A3, * B
```

Dane:

```
DANA DLA A2 = 123.4
DANE DLA BLOKU I1:
   1     -2
I (2) = 3   +4
   *

DANE DLA  A1 :
A1 (0) = 1.1    A1 (1) = 1.2    A1 (2) = 1.3    A1 (3) = -1.4
   *

I2 = 12
A3 = 123.4
TU NIE PISALISMY GWIAZDKI GDYŻ Z PUNKTU WIDZENIA CZYTAJ
A3 JEST ZMIENNA PROSTA:
B = 12              (oznacza 12.)
*                   (gwiazdka jest potrzebna mimo że B jest
                     blokiem jednoelementowym)
```

Wynik: `A2 = 123.4`; `I1(0..3) = 1, -2, 3, 4`; `A1(0..3) = 1.1, 1.2, 1.3, -1.4`; `I2 = 12`; `A3(0) = 123.4` (zmienna prosta); `B(0) = 12.` [wniosek z reguł; książka podaje wyłącznie dane]. Komentarze `DANA DLA A2 =`, `I (2) =`, `A1 (0) =` zaczynają się literą i kończą na `=`; `DANE DLA BLOKU I1:` na `:`.

**Przykład 3 (błędny)** [G 131]: `CZYTAJ : A,B` z danymi `DANE :` / `B = 7.3` / `A = 1.2` — „Niezależnie od komentarzy A otrzyma wartość 7.3 a B wartość 1.2” [pewne].

**Przykład 4** [G 132]: `CZYTAJ : A,B`; dane (wg druku) `DANE :              B = 7.3` / `A = 1.2` / `C = 4.4`; objaśnienie: „Dwie liczby zostały napisane w jednym wierszu, A otrzyma wartość 1.2 a B wartość 4.4, reszta wiersza po 1.2 zostanie pominięta.” **Układ wiersza w druku przeczy objaśnieniu**: liczba 7.3 stoi w wierszu z napisem `DANE :`, a nie z `1.2`. Przy układzie z druku `A = 7.3`, `B = 1.2`. Objaśnienie ma sens, gdy `1.2` i `7.3` stoją w jednym wierszu (np. `A = 1.2    B = 7.3`). Obraz strony potwierdza układ z druku [sprzeczność, p. 9]. Z objaśnienia wynika jednak **pewna reguła**: po liczbie zmiennej prostej reszta wiersza jest pomijana, a następna zmienna dostaje pierwszą liczbę z następnego wiersza.

**Przykład 5 (błędny)** [G 132]: `BLOK (4) : A`, `CZYTAJ : * A`, dane `1 2` / `3` / `4` / `*` — „Zbyt mało liczb dla nadania wartości wszystkim zmiennym indeksowanym” (blok ma 5 elementów, `BLOK (4)` to indeksy 0–4, dane mają 4 liczby) → błąd `IL` (p. 5).

**Przykład 6 (błędny)** [G 132–133]: `BLOK (3) : A,B`, `CZYTAJ : * A, * B`; dane w dwóch wierszach (`1 2 3 4` i `1.1 1.2 1.3 1.4`) i gwiazdka po drugim (brak gwiazdki po pierwszym). „Jest to wyjątkowo nieprzyjemny błąd gdyż dane bloku są czytane aż do gwiazdki włącznie i sygnalizacja błędu następuje dopiero po napotkaniu jej. Tymczasem liczby przewidziane dla bloku B będą czytane do następnych miejsc po bloku A tj. poza pamięć maszyny i wcześniej będzie przerwane wykonywanie programu, zanim zostaniemy poinformowani przez program.”

### 4.4. `CZYTAJ WIERSZ`

```
CZYTAJ WIERSZ: a1, a2,...,an
```

`ai` — nazwy **bloków całkowitych** (tablic, struktur), bez gwiazdki [G 134] [pewne]. Dosłownie [G 134]:

> „Zdanie to powoduje przeczytanie kolejnych wierszy tekstu z bieżącego symbolicznego urządzenia wejściowego do kolejnych bloków (tablic, struktur) wymienionych na liście parametrów. Ostatnim przeczytanym znakiem wiersza jest NL. Czytanie znaków polega na nadawaniu kolejnym zmiennym indeksowanym, poczynając od elementu zerowego, wartości równych kodom (w KW6) kolejnych znaków wiersza czytanego. Czytane są wszystkie znaki występujące w wierszu, wiersze puste nie są pomijane.”

> „(…) czytanie jest kończone po napotkaniu NL a nie po nadaniu wartości wszystkim elementom bloków, co z kolei może spowodować «zamazanie» innych obszarów pamięci bez sygnalizacji błędu, w szczególnym przypadku może nastąpić przerwanie pracy programu spowodowane przekroczeniem obszaru pamięci przewidzianego dla danego programu.”

> „W przypadku, gdy dane dziesiętne dla CZYTAJ są przemieszane z tekstami pobieranymi przez CZYTAJ WIERSZ należy pamiętać, że zdanie CZYTAJ pobiera całe wiersze włącznie z NL.”

Reguły: jeden wiersz na jeden blok z listy; element `k` bloku = kod KW6 `k`-tego znaku (w tym spacji, kod 1); **element po ostatnim znaku to NL (58)**; brak kontroli rozmiaru. Obowiązuje pełna zgodność z `DRUKUJ WIERSZ`: wczytany wiersz drukuje się zdaniem `DRUKUJ WIERSZ`. Przykład z G [G 135]: `BLOK (150-1) : B,A`, `CALKOWITE : I,A`, `CZYTAJ WIERSZ : A`, potem `GDY A (I) = 48 : 1 ...` — program sprawdza znaki wiersza kodami (tu 48, 58). Błędne: blok ułamkowy, gwiazdka przed nazwą [G 135]. Wiersz w danych ma co najwyżej 120 znaków [G 378; JL 94].

Zbyt długi wiersz bez deklarowanego zapasu: „Gdyby nie był zadeklarowany blok B, to przy czytaniu wiersza składającego się z więcej niż 150 znaków już w momencie wykonywania zdania CZYTAJ WIERSZ program zostałby przerwany z powodu przekroczenia zakresu pamięci” [G 135]; przyczyna zakończenia 511 („zbyt długi wiersz przekraczający zakres bloku”) [G 396]. JL: „BLOK (45): TYT” oznacza wiersz najwyżej 46 znaków [JL 94].

ZAM-2: czyta od skrajnie lewego znaku do `P.K.` włącznie; wartość = kod z tablicy 1; znaki po „Litery” (do następnego „Cyfry”) mają jedynkę na 12. pozycji słowa; ostatnim znakiem zawsze `P.K.` [W2 145–146] [pewne]. W ZAM-2 `P.K.` kończy wiersz i przy `GDY W(I)=...` testuje się kody dalekopisowe [W2 66–67].

### 4.5. `CZYTAJ OKTALNIE`

```
CZYTAJ OKTALNIE : a1,a2,...,an
```

[G 136–137] [pewne]: jak `CZYTAJ`, ale dane są **liczbami oktalnymi**; „Zdania CZYTAJ i CZYTAJ OKTALNIE różnią się tylko postacią samych danych, pozostałe uwagi odnoszące się do zdania CZYTAJ są słuszne również dla czytania oktalnego. Postać danych oktalnych i reguły zamiany oktalnych krótkich na długie są takie same jak podano w opisie danych TABLICY OKTALNEJ.” Reguły TABLICY OKTALNEJ [G 76–77]:

- zmienna/blok **całkowity**: tylko liczby oktalne krótkie (do 8 cyfr);
- zmienna/blok **ułamkowy**: liczby długie (9–16 cyfr) lub krótkie; krótka jest przekształcana w długą przez dopisanie **8 zer z prawej** (krótka dopełniona zerami z przodu do 8 cyfr): `77.00.77` → `00.77.00.77.00.00.00.00` [G 77–78; zob. rozdz. 03, p. 4.1];
- separatory (spacja, NL) i komentarze jak w danych dziesiętnych; kropki w liczbie rozdzielają grupy cyfr (rozdz. 03).

Przykład [G 136–137]:

```
CALKOWITE : I,J
BLOK (2) : J,A,C
CZYTAJ OKTALNIE : B, * J,-
                   * A,C,I
STOP NASTEPNY
KONIEC
WARTOSC B : 11. 22. 11. 1
DANE DLA J:
   1234.1234  111.222.33  1234
      *
   A (0) = 1234567.012
   A (1) = 1234
   A (2) = 12345.12345.12345.1
      *
   C DLA CZYTAJ OKTALNIE JEST ZMIENNA
   PROSTA = 12345.12345670
   I : 12    KONIEC DANYCH.
```

Wartości wg reguł [wniosek]: `B` (ułamkowa, prosta) = krótka `11.22.11.1` = cyfry `1122111`, czyli `01.12.21.11` + `00.00.00.00`; `J(0..2)` = `12.34.12.34`, `11.12.22.33`, `00.00.12.34` (całkowite, krótkie); `A(0)` = `1234567.012` (10 cyfr, długa, dopełniona zerami z przodu do 16) = `00.00.00.12.34.56.70.12`; `A(1)` = `1234` (krótka → `00.00.12.34.00.00.00.00`); `A(2)` = `12345.12345.12345.1` (16 cyfr) = `12.34.51.23.45.12.34.51`; `C(0)` = `12345.12345670` (13 cyfr) = `00.01.23.45.12.34.56.70`; `I` = `12` = `00.00.00.12`. **Niejasność**: w `WARTOSC B : 11. 22. 11. 1` występują spacje po kropkach, a spacja jest separatorem liczb; obraz strony potwierdza spacje. Prawdopodobnie są nieistotne w liczbie oktalnej (jak w zdaniach), ale reguła dla danych tego nie mówi [p. 9].

Błędy: cyfry 8 i 9 w danych oktalnych są pomijane („Cyfra ta została pominięta, a pozostałe cyfry tworzą liczbę”, `ZP` pkt 2) [G 390]; koniec danych: `NC` [G 388]. ZAM-2: „Wszystkie reguły rozkazu CZYTAJ odnoszą się do rozkazu CZYTAJ OKTALNIE, z tym że przez liczbę rozumiemy słowo bulowskie” [W2 146]. JL: dane oktalne bez tekstów: `00024674` (krótkie), `0002473107124562` (długie) [JL 95].

### 4.6. `DRUKUJ OKTALNIE`

```
DRUKUJ OKTALNIE : a1,a2,...,an
```

`ai` — **wyrażenia arytmetyczne** (nie logiczne, nie `*A`); lista równoważna ciągowi zdań z jednym elementem [G 138] [pewne]. Dosłownie [G 138]:

> „1. Jeżeli wyrażenie a1 jest całkowite to wartość jego będzie wypisana jako liczba oktalna krótka ośmiocyfrowa z kropkami umieszczonymi co dwie cyfry. 2. Jeżeli wyrażenie a1 jest ułamkowe to wartość jego będzie wypisana jako liczba oktalna długa 16 cyfrowa z kropkami rozmieszczonymi również co dwie cyfry. Liczba oktalna krótka zajmie na arkuszu wydawniczym 11 pozycji a liczba oktalna długa 23 pozycje.”

Reguły [pewne]: całkowite → 8 cyfr oktalnych `dd.dd.dd.dd` (11 znaków); ułamkowe → 16 cyfr `dd.dd.dd.dd.dd.dd.dd.dd` (23 znaki); **bez znaku, bez zer pomijanych, bez spacji przed ani po**. Wartość całkowita ujemna jest drukowana jako jej 24-bitowy wzorzec (reprezentacja — rozdz. 03; przykład nie podany). Wartość logiczna: najpierw `a [ b`, potem `DRUKUJ OKTALNIE : a` [G 139–140] (rozdz. 04). Błędne: `* A`, `77.77.02` (stała oktalna nie jest wyrażeniem arytmetycznym) [G 139].

Przykłady [G 139]:

```
CALKOWITE : I,J
BLOK (2) : A,I
DRUKUJ OKTALNIE : (16 + 9) ◊ 2
DRUKUJ OKTALNIE : 1.0
   ---------
DRUKUJ OKTALNIE : A,I
DRUKUJ OKTALNIE : 9,2
```

| Zdanie | Wydruk wg G |
|---|---|
| `DRUKUJ OKTALNIE : (16 + 9) ◊ 2` | `00.00.00.62` („gdyż jest to liczba całkowita 50”) |
| `DRUKUJ OKTALNIE : 1.0` | `20.00.00.00.00.00.00.01` („wyrażenie arytmetyczne ułamkowe o wartości 1.0 ma taką postać oktalną”) |
| `DRUKUJ OKTALNIE : 9,2` | `00.00.00.1100.00.00.02` |

**O wydruku `00.00.00.1100.00.00.02`.** Można go uznać za „prawdopodobnie błąd druku (cztery cyfry w jednej grupie)”. **To nie błąd druku**: lista `9,2` to dwa wyrażenia całkowite, drukowane po kolei bez separatora: `9` = oktalnie `11` → `00.00.00.11`, `2` → `00.00.00.02`, razem `00.00.00.11` + `00.00.00.02` = `00.00.00.1100.00.00.02` [wniosek, w pełni zgodny z regułą: kolejne wydruki bez odstępu, p. 2.6]. Cztery cyfry `1100` to koniec jednej liczby i początek drugiej. Obraz strony potwierdza odczyt.

Wydruki JL [JL 97, 157] potwierdzają format: `A [00024673` → `00.02.46.73`, `B [7152034643215760` → `71.52.03.46.43.21.57.60`; w przykładzie 13: `00.00.00.03`, `43.57.61.02 34.20.16.75` (liczby długie) [JL 157]. W JL 157 wydruki oktalne dwóch liczb są rozdzielone `spacja`.

ZAM-2: słowo drukowane 6 lub 12 cyframi z kropkami co **3** znaki; 15 pozycji; 7 pozycji dla zmiennej całkowitej; lista zmiennych prostych lub indeksowanych jednym indeksem [W2 149] [pewne]. W C1 zdanie nazywa się `DRUKUJ SŁOWO` w spisie zdań, a w opisie `DRUKUJ OKTALNIE` [C1 notatki cz1_b; sprzeczność nazw].

### 4.7. Czytanie bez zdania `CZYTAJ`: funkcja `CCC`

`CCC` czyta jedną liczbę całkowitą z bieżącego wejścia: „Liczba całkowita na wejściu jest to ciąg cyfr dziesiętnych poprzedzony ewentualnie znakiem minus lub plus.” Pomija znaki przed liczbą, kończy na pierwszym znaku nienależącym do liczby, pomija ciągi od `:` do `LF`; opcjonalny argument (blok jednoelementowy przez nazwę) dostaje kod KW6 ostatnio przeczytanego znaku. Przykład: tekst `ALA 23 ; - 2*` → `L = 23`, `I = 7` (kod `;`), potem `L1 = -2`, `I = 5` (kod `*`). Przekroczenie zakresu zapala nadmiar stałoprzecinkowy [G 313] [pewne]. Funkcje `CZD` i `DRD` (dwuprecyzja) — rozdz. 03, p. 8.

---

## 5. Błędy wykonania i przyczyny zakończenia związane z we/wy

G Dodatek H: „Informacja o powstałym błędzie wypisywana jest na aktualne wyjście symboliczne programu w następującej postaci: dwie litery określające rodzaj błędu, poprzedzone ciągiem kilkudziesięciu gwiazdek” [G 386] [pewne]. Dokładna liczba gwiazdek nie jest podana.

| Błąd | Sytuacja | Skutek | Źródło |
|---|---|---|---|
| `BC` | błędna postać liczby w `CZYTAJ`; dla zmiennej prostej dodatkowo `NG`; dla elementu bloku natychmiastowe zakończenie czytania, może pojawić się `IL`; wartość nieokreślona | program liczy dalej | [G 387] |
| `BK` | koniec danych w `CZYTAJ` | przyczyna zakończenia **62** (stop) | [G 387] |
| `NC` | koniec danych w `CZYTAJ OKTALNIE` | 62 | [G 388] |
| `NU` | koniec danych w `CZYTAJ WIERSZ` | 62 | [G 388] |
| `QQ` | koniec danych w funkcji `CZD` | 62 | [G 389] |
| `NG` | zamiast liczby (dla zmiennej prostej) pobrano gwiazdkę; wartość przypadkowa | program liczy dalej | [G 388] |
| `IL` | liczba liczb przed gwiazdką ≠ rozmiar bloku; „liczby najpierw czytane są aż do natrafienia na gwiazdkę a następnie sprawdzana jest ilość”; przy zbyt wielu danych możliwe przekroczenie pamięci i „sygnalizacja systemowa o wykonaniu nielegalnego rozkazu” | po sygnalizacji liczy dalej | [G 388] |
| `PC` | liczba drukowana (`DRUKUJ (a,b)` itd.) nie jest ułamkowa — prawdopodobnie zmienna nie dostała wartości; „po sygnalizacji drukuje się zadaną wartość” | liczy dalej | [G 389] |
| `ZP` (pkt 2) | w danych oktalnych cyfra 8 lub 9 — pominięta | liczy dalej | [G 390] |
| `SE`, `DL`, `OD` | numer urządzenia symbolicznego poza 0–31 w `SEL`, `DOL`, `ODL` | 62 | [G 388–389] |

Przyczyny zakończenia związane z we/wy [G 396–397]: 507 — dla wejścia lub wyjścia symbolicznego nie określono dekodera; 508 — pisanie lub czytanie z/na urządzenie symboliczne bez wykonania `DOL`; 509 — `ODL` bez `DOL`; 510 — niewłaściwy dekoder; 511 — nielegalny rozkaz, najczęściej przy „przekroczeniu zakresu bloków”, **braku gwiazdki w bloku danych** i **zbyt długim wierszu** w `CZYTAJ WIERSZ`; 517–520 — błędy `DOL`.

Błędy `DRUKUJ` z błędnymi parametrami (`a3 > a1+a2`, `a3 < 0`, brak wartości zmiennej) — w Dodatku H jedynie `PC` (p. 2.5, 9). Błędy translatora związane z we/wy: 7 (`TEKST WIERSZY`), 9 (liczba oktalna > 16 cyfr lub cyfra 8/9), 4 (niepoprawna liczba, także w danych `TABLICA`) [G 378].

---

## 6. Różnice ZAM-2 ↔ ZAM-41 i M22 (krótko)

| Zagadnienie | ZAM-41 (G, SB, JL) | ZAM-2 (W2, C1) | M22 |
|---|---|---|---|
| Urządzenie | symboliczne, `SEL`/`DOL`/`ODL`, KW6 [G 109] | stała taśma pięciokanałowa, dalekopis, kod Ferranti/M-2 [C1 12–15] | czytnik, perforator; `WEJSCIE p`, `WYJSCIE p` [M22 55] |
| Koniec wiersza | NL = LF (58) [G 326] | `P.K.` = CR [W2 145] | symbol karetka / linia |
| Parametry `DRUKUJ` | `(a1)`, `(a1,a2)`, `(a1,a2,a3)`; separator `,` lub `.` | tylko `(I)` i `(I.J)`; separator `.` [W2 147] | `DRLICZBE(p:q)` ułamkowe, `DRLICZBE(p)` całkowite [M22 56] |
| Plus | całkowite: spacja; ułamkowe: `+` | całkowite: opuszczony; ułamkowe: `+` [W2 148] | początkowe zera i „+” pomijane; po liczbie 2 spacje [M22 56] |
| Zero | `+0.00`; całkowite `0` (nieopisane) | `0` lub `-0` zależnie od znaku [W2 148] | — |
| Zbyt małe pole | drukuje minimalnie (całkowite) lub postać wykładnicza (ułamkowe) [G 111, 114] | **maszyna się zatrzymuje, sygnalizując błąd** [W2 148] | — |
| Skala | brak; liczby zmiennoprzecinkowe | skala z `USTAW SKALE` określa format wydruku [W2 148] | — |
| Postać wykładnicza | tak (`E±dd`) | **nie ma** | — |
| `STRONA` | tak (`FF`) | nie ma | `STRONA p` |
| `DRUKUJ OKTALNIE` | 8 lub 16 cyfr, kropki co 2 | 6 lub 12 cyfr, kropki co 3; 15 lub 7 pozycji [W2 149] | — |
| Wiersz maks. | 120 (źródło), druk wg drukarki [G 378; KO 24] | 69 [W2 147, 152] | — |
| `TEKST` | zachowuje wewn. spacje; pomija nieistotne na początku/końcu [G 123] | jw. [W2 150] | `NAPIS tekst #` (do `#`, pierwsze spacje pomijane) [M22 57] |
| Dane | spacja separatorem, komentarz od litery do `=`/`:`/NL [G 130] | komentarz od litery do `=` lub `:`; bez NL jako terminatora [W2 144–145] | czytnik: `CZLICZBE X`, `CZTEKST A` (do `#`), `CZSYMBOL`; liczby oddzielone spacją, linią lub powrotem [M22 56] |
| Dziesiętny separator | kropka | kropka | **przecinek** (`7,2`) [M22 14–15] |

M22 używa zupełnie innych nazw (`DRLICZBE`, `CZLICZBE`, `DRTEKST`, `NAPIS`) i jest tylko wspomniany; szczegóły w rozdz. 12. Przykład M22 [M22 14–15]: `DRLICZBE(3:2):A:B:C` przy `A=8`, `B=7,2`, `C=-3,14` daje (druk): `␣␣␣ 8,00␣␣␣ 7,20 ␣␣ -3,14`; „każda liczba ujemna zaopatrzona będzie w znak minus, a liczba dodatnia będzie poprzedzona spacją” [M22 14] (z tekstu), a tablica rozkazów mówi „początkowe zera i + pomijane; po liczbie 2 spacje” [M22 56] — odstępy w druku niespójne, nieużyteczne jako test.

**Dodatek C G** wprost: dla we/wy istotne są punkty b) (kod FERRANTI → KW6), f) (CR → LF) i brak zmian w składni `DRUKUJ`/`CZYTAJ` w wykazie różnic; formalnie nie wymieniono zniknięcia ograniczenia 69 znaków ani zmiany postaci wydruku [G 326–327]. Wszystkie różnice w tabeli wyżej wynikają z porównania opisów, nie z listy Dodatku C [wniosek].

---

## 7. Przypadki testowe

Oznaczenia: `␣` = spacja, `⏎` = NL (koniec wiersza; wydruk to `CR LF`). Wydruk jest **ciągiem znaków**: kolejne zdania dopisują do bieżącego wiersza. Kolumna „Wydruk oczekiwany” jest zgodna z regułami z p. 2–4; gdy druk w książce różni się, podano oba (p. 9). „Pewność”: `p` — przykład z książki z jawnie podanym wydrukiem zgodnym z regułą; `w` — wydruk **wyliczony** z reguły (książka go nie podaje); `s` — sprzeczność druku z regułą. Liczbowe wydruki z tabel 7.1–7.4 (poza I6 i J9) **sprawdzono programem** implementującym algorytm z p. 8: wszystkie zgodne (jedyna różnica: końcowa spacja pola wykładnika, niewidoczna na końcu wiersza w J4).

### 7.1. `DRUKUJ (a1)` — całkowite (ZAM-41)

| # | Program | Wydruk oczekiwany | Źródło / pewność |
|---|---|---|---|
| I1 | `DRUKUJ (3) : 5` | `␣␣␣5` | [G 112] p |
| I2 | `DRUKUJ (4) : 5,17,-241,-4321,100` | `␣␣␣␣5␣␣␣17␣-241-4321␣␣100`; **druk G:** `␣␣␣␣5␣␣␣17␣-241␣4321␣␣100` | [G 112] s (p. 2.8) |
| I3 | `B=12`, `A=3`, `DRUKUJ (A) : 5+B` | `␣␣17` | [G 112] w |
| I4 | `DRUKUJ (1) : -4, 125, 3456, - 1234` | `-4␣125␣3456-1234` | [G 112] p |
| I5 | `DRUKUJ (100) : 1234` | 47 spacji, potem `1234` (pole 51 znaków) | [G 112] p |
| I6 | `DRUKUJ (51) : 7` | jak `DRUKUJ (50) : 7`: 50 spacji + `7` | [G 111] w |
| I7 | `DRUKUJ (5) : 8000 000 + 7000 000` | ustawia wskaźnik nadmiaru; „drukowany wynik będzie błędny” | [G 113]; wartość nieokreślona, test tylko flagi |

### 7.2. `DRUKUJ (a1,a2)` — stałoprzecinkowe (ZAM-41)

| # | Program | Wydruk oczekiwany | Źródło / pewność |
|---|---|---|---|
| F1 | `DRUKUJ (3,2) : 24.789` | `␣+24.79` | [G 114] p |
| F2 | `DRUKUJ (3,2) : -1.744` | `␣␣-1.74` | [G 114] p |
| F3 | `DRUKUJ (3,2) : 0.002` | `␣␣+0.00` | [G 114] p |
| F4 | `DRUKUJ (3,0) : 24.789` | `␣+25` | [G 114] p |
| F5 | `DRUKUJ (0,3) : 0.02` | `+.020`; **druk G:** `␣+.020` | [G 114] s (p. 2.8) |
| F6 | `DRUKUJ (20,1) : -3.15` | 19 spacji + `-3.2` (razem 23 znaki) | [G 114] p |
| F7 | `DRUKUJ (3,2) : 7` | `␣␣+7.00` | [G 114] p |
| F8 | `DRUKUJ (4,2) : (5 + PWK(5 ◊ 5 - 4 ◊ 1 ◊ 6)) /2` | `␣␣␣+3.00` | [G 114] p |
| F9 | `DRUKUJ (1,2) : 23.7` | `+2.37E+1␣` (9 znaków) | [G 115] p |
| F10 | `DRUKUJ (1,2) : 9.995` | `+1.00E+1␣` (G: „jak wyżej, gdyż po zaokrągleniu argument równy będzie 10.00”) | [G 115] w |
| F11 | `DRUKUJ (3,3) : -7.2E-4` (z danych przykładu 1 CZYTAJ, p. 4.3) | `␣␣-0.001` | w |

### 7.3. `DRUKUJ (a1,a2,a3)` — zmiennoprzecinkowe (ZAM-41)

| # | Program | Wydruk oczekiwany | Źródło / pewność |
|---|---|---|---|
| E1 | `DRUKUJ (3,2,4) : 12345.67` | `+123.46E+2␣` | [G 117] p (przypadek 1) |
| E2 | `DRUKUJ (3,2,4) : 0.1234567` | `␣+12.35E-2␣` | [G 117] p (przypadek 2) |
| E3 | `DRUKUJ (4,2,4) : 123.4567` | `␣+123.46␣␣␣␣` | [G 117] p (przypadek 3) |
| E4 | `DRUKUJ (3,2,4) : +12345,-12, 1` | `+123.45E+2␣␣-12.00␣␣␣␣␣+10.00E-1␣`; druk G ma pionowe kreski jako znaczniki granic pól: `+123.45E+2␣\|␣ -12.00␣␣␣␣\|␣+10.00E-1␣` | [G 117] p (kreski to adnotacja, nie znak; p. 9) |
| E5 | `DRUKUJ (3,2,0) : 0.002` | `␣␣+0.00␣␣␣␣` | [G 117] p |
| E6 | `DRUKUJ (4,2,7) : 4321`; `DRUKUJ (4,2,-1) : 4321` | błędy użycia; zachowanie maszyny nieopisane | [G 117] |

### 7.4. Wydruki z prawdziwej maszyny ZAM-41 (JL) — kontrola reguł

Ponieważ wydruki JL pochodzą z drukarki wierszowej, mogą służyć do testów jako dane niezależne od G. Skan jest pochylony, a odstępy odczytane ze skośnego skanu są przybliżone, więc porównywać **zawartość pól i szerokość pola** (wartości liczbowe od kolumn).

| # | Zdanie, wartość | Pole oczekiwane | Źródło |
|---|---|---|---|
| J1 | `drukuj(8.3):x(k),y(k)` przykład 11: x = 1, y = 2625 | `␣␣␣␣␣␣␣+1.000` + `␣␣␣␣+2625.000` (po 13 znaków) | [JL 148] p |
| J2 | to samo: z = 11528815 | `+11528815.000` (pole 13 pełne, bez odstępu od poprzedniej liczby: wydruk `+7.000+11528815.000`) | [JL 148] p |
| J3 | z ≈ 199998397 (dla x=10) | `+19999839.700E+1␣` (wydruk `+10.000+19999839.700E+1`) | [JL 148] p |
| J4 | z ≈ 51199993597 (dla x=20) | `+51199993.597E+3␣` | [JL 148] p |
| J5 | `*5)drukuj(5,3):zb(j)`, `spacja 3`, `drukuj(1,5,6):zb(j)`, `linia` (przykład 13), `zb` = 3.6; 7.5; 21; 40.8; 18 | wiersze: `␣␣␣␣+3.600␣␣␣+3.60000␣␣␣␣`; `␣␣␣␣+7.500␣␣␣+7.50000␣␣␣␣`; `␣␣␣+21.000␣␣␣+2.10000E+1␣`; `␣␣␣+40.800␣␣␣+4.08000E+1␣`; `␣␣␣+18.000␣␣␣+1.80000E+1␣` | [JL 155, 157] p (wartości i postać; odstępy w druku przybliżone) |
| J6 | `drukuj(4,5,6):zb(i)` + `spacja` (przykład 13, `zb` jak wyżej) | pole 11 + 4 spacje + `spacja`: np. 3.6 → `␣␣␣+3.60000␣␣␣␣␣`, 21 → `␣␣+21.00000␣␣␣␣␣`; odstęp między liczbami to 4 + 1 spacje plus wiodące spacje pola następnej liczby (3 dla `+7.50000`, 2 dla `+21.00000`), czyli 7–8 spacji (druk: ok. 8) | [JL 156, 157] p |
| J7 | `DRUKUJ (3.4) : AZ, WH`, `AZ = 33.82`, `WH = -168.333` | `␣+33.8200-168.3330` (18 znaków: „(1 + 3 + 1 + 4) x 2”) | [JL 96] p (rysunek) |
| J8 | `DRUKUJ (2,3,5) : A`, `A = 5.1257` | `+51.257E-1␣` (JL: „51.257 E - 01”) | [JL 97] p |
| J9 | `drukuj(10):alfa,beta,gama`, przykład 10: 22, 55, 6 | pola po 11 znaków, bez plusa: `␣␣␣␣␣␣␣␣␣22␣␣␣␣␣␣␣␣␣55␣␣␣␣␣␣␣␣␣␣6` | [JL 144] w (wartości odczytane z wydruku, odstępy przybliżone) |

Uwaga: wartości `z` w J2–J4 pochodzą z arytmetyki maszyny (38-bitowa mantysa); tester powinien porównywać **formatowanie danej wartości**, a nie obliczenie funkcji.

### 7.5. `SPACJA`, `LINIA`, `STRONA`, `TEKST`, `TEKST WIERSZY`, `DRUKUJ WIERSZ`

| # | Program | Wydruk oczekiwany | Źródło / pewność |
|---|---|---|---|
| S1 | `SPACJA` | `␣` | [G 118] p |
| S2 | `SPACJI : 1`, `SPACJI 1` | `␣` każde | [G 118] p |
| S3 | `SPACJA : 0` | pusty | [G 118] p |
| S4 | `I = 4`, `DRUKUJ (1) : 123`, `SPACJI I+2`, `DRUKUJ (1) : 4567`, `SPACJI -I` | `␣123␣␣␣␣␣␣␣4567␣␣␣␣` (6 spacji z `SPACJI` + spacja znaku `␣4567`); druk G: `␣123␣␣␣␣␣␣\|␣4567␣␣␣␣` z kreską jako znacznikiem | [G 118–119] p |
| L1 | `LINIA`, `DRUKUJ (1) : 1234`, `LINIA`, `DRUKUJ (1) : 12345`, `DRUKUJ (2) : 1` | `⏎␣1234⏎␣12345␣␣1` (dwa niepuste wiersze po pierwszym `⏎`) | [G 120–121] p |
| L2 | `LINIA 0` | tylko `CR` (powrót karetki bez przejścia do następnej linii) | [G 120] p |
| L3 | `LINIA 2` | `⏎⏎` (jeden pusty wiersz) | [G 120; M22 14; SB 41] p |
| T1 | `LINIA`, `DRUKUJ (1) : 123`, `TEKST`/`  TO␣␣JEST␣␣TE`, `TEKST`/`  KST`, `DRUKUJ (1) : 1234` | wg reguł `⏎␣123TO␣␣JEST␣␣TEKST␣1234`; **druk G:** `123TO␣␣JEST␣␣TEKST␣1234` | [G 123–124] s (p. 9) |
| T2 | `TEKST`, pusty wiersz, `MOWA` | pusty wiersz jest tekstem; `MOWA` — błędne zdanie | [G 124] p |
| TW1 | `LINIA`, `TEKST WIERSZY 5`, wiersze `1`…`5` | `⏎1⏎2⏎3⏎4⏎5⏎` | [G 125] w |
| TW2 | `TEKST WIERSZY 3`, wiersze `ZA DUŻO TYCH ROZKAZÓW (OKOŁO 25)` itd. | 3 wiersze, każdy z końcowym NL, spacje początkowe zachowane | [JL 98] jedno źródło |
| W1 | `CALKOWITE: A,I`, `BLOK (120) : A`, `LINIA`, `A (=I)= 48`, `A (120) = 58`, `DRUKUJ WIERSZ : A` | `⏎` + 120 znaków `0` + `⏎`; **G twierdzi:** „120 cyfr 1” | [G 127] s (kod `1` = 49; p. 9) |
| W2 | `CZYTAJ WIERSZ : TYT` z danymi `OBLICZANIE MACIERZY ROWNAN`, `DRUKUJ WIERSZ : TYT` | `OBLICZANIE MACIERZY ROWNAN⏎` (JL pokazuje kropkę na końcu; nie ma jej w wierszu danych) | [JL 94, 97] jedno źródło |

### 7.6. `CZYTAJ`, `CZYTAJ WIERSZ`, `CZYTAJ OKTALNIE`

Wejście → stan zmiennych (wszystkie według reguł p. 4; książka nie podaje wyniku).

| # | Program i dane | Wynik | Źródło / pewność |
|---|---|---|---|
| R1 | `CZYTAJ: A,B,C`; `DANE PROGRAMU:`/`A = 1.7`/`14`/`C : -7.2E-4` | `A=1.7`, `B=14.`, `C=-7.2E-4` | [G 130] w |
| R2 | przykład 2 z p. 4.3 | `A2=123.4`; `I1=1,-2,3,4`; `A1=1.1,1.2,1.3,-1.4`; `I2=12`; `A3(0)=123.4`; `B(0)=12.` | [G 131] w |
| R3 | `CZYTAJ : A,B`; `DANE :`/`B = 7.3`/`A = 1.2` | `A=7.3`, `B=1.2` | [G 131] p |
| R4 | `CZYTAJ : A,B` z przykładu 4 | wg druku: `A=7.3`, `B=1.2`; wg objaśnienia G: `A=1.2`, `B=4.4` | [G 132] s (p. 9) |
| R5 | `BLOK (4) : A`, `CZYTAJ : * A`, dane `1 2`/`3`/`4`/`*` | błąd `IL` (4 liczby, rozmiar 5) | [G 132; 388] p |
| R6 | `BLOK (3) : A,B`, `CZYTAJ : * A, * B`, dane `1 2 3 4`/`1.1 1.2 1.3 1.4`/`*` | błąd `IL`; dane `B` wchodzą w pamięć poza blokiem | [G 132–133] p |
| R7 | `CALKOWITE : A,B`, `CZYTAJ : A,B,C` z danymi `A=1`/`B=-3`/`C=2.` (SB 36) | `A=1`, `B=-3` (całkowite), `C=2.` (ułamkowa) | [SB 36] p |
| R8 | `CZYTAJ : A, B, C` z `DANE:`/`C=1.`/`B=-3.`/`A=2.` | `A=1.`, `B=-3.`, `C=2.` (kolejność czytania) | [SB 35–36] p |
| R9 | dane `1.2` zmiennej całkowitej | błąd (`BC`, p. 5) | [G 129; 387] w |
| O1 | przykład `CZYTAJ OKTALNIE` (p. 4.5) | `B=01.12.21.11.00.00.00.00`; `J=12.34.12.34, 11.12.22.33, 00.00.12.34`; `A(0)=00.00.00.12.34.56.70.12`; `A(1)=00.00.12.34.00.00.00.00`; `A(2)=12.34.51.23.45.12.34.51`; `C=00.01.23.45.12.34.56.70`; `I=00.00.00.12` | [G 136–137] w |

### 7.7. `DRUKUJ OKTALNIE`

| # | Program | Wydruk oczekiwany | Źródło / pewność |
|---|---|---|---|
| D1 | `DRUKUJ OKTALNIE : (16 + 9) ◊ 2` | `00.00.00.62` | [G 139] p |
| D2 | `DRUKUJ OKTALNIE : 1.0` | `20.00.00.00.00.00.00.01` | [G 139] p |
| D3 | `DRUKUJ OKTALNIE : 9,2` | `00.00.00.1100.00.00.02` (= `00.00.00.11` + `00.00.00.02`) | [G 139] p (interpretacja, p. 4.6) |
| D4 | `A [ 00024673`, `DRUKUJ OKTALNIE : A` (JL; zapis przypisania `A [ ...` — rozdz. 04) | `00.02.46.73` | [JL 97] p |
| D5 | `B [ 7152034643215760`, `DRUKUJ OKTALNIE : B` | `71.52.03.46.43.21.57.60` | [JL 97] p |
| D6 | `DRUKUJ OKTALNIE : * A`; `DRUKUJ OKTALNIE : 77.77.02` | błędy (nie wyrażenia arytmetyczne) | [G 139] p |

### 7.8. Program SB z drukowaniem (SB 39–42)

Program [SB 39–40]:

```
CALKOWITE : N,M
CZYTAJ : N,M,A,DELTA
LINIA 1
TEKST :
DRUKOWANIE WYNIKOW
LINIA 2
TEKST :
N =
DRUKUJ (3) : N
SPACJA 2
TEKST :
M =
DRUKUJ (3) : M
LINIA 1
TEKST :
A =
DRUKUJ (3.3) : A
LINIA 1
TEKST :
DELTA =
DRUKUJ (2.5) : DELTA
STOP NASTEPNY
```

Dane: `127`, `-5`, `6.`, `0.321`. **Wydruk wg reguł G** (wiersze po `⏎`):

```
⏎
DRUKOWANIE WYNIKOW⏎
⏎
N =␣127␣␣M =␣␣-5⏎
A =␣␣+6.000⏎
DELTA =␣+0.32100
```

SB pokazuje wydruk `N=+127 M=  -5` / `A= +6.000` / `DELTA= +0.32100` (`DRUKOWANIE WYNIKOW`, pusty wiersz) [SB 42]. Różnice względem reguł G: `+127` (SB) a `␣127` (G), brak spacji w `N=` (program ma `N =`; tekst `TEKST` zachowuje wewnętrzną spację), pole `(3.3)` o jedną spację krótsze. SB tłumaczy „pierwsze 2 pozycje opuszczone” dla `-5` przy `(3)` [SB 42], co zgadza się z G. **Nie używać wydruku SB jako testu dokładnego**; kolejność wierszy i liczba pustych wierszy jest pewna.

SB 22 (równanie kwadratowe `A = 1`, `B = -3`, `C = 2`, `DRUKUJ (2.3) : X1, X2`, `X1 = 1`, `X2 = 2`): wydruk wg reguł `␣+1.000␣+2.000` [w].

### 7.9. ZAM-2 (W2)

| # | Program | Wydruk | Źródło / pewność |
|---|---|---|---|
| Z1 | W2 przykład 3: `USTAW SKALE DZIESIETNIE: 3`, `U=1.`, `V=4.`, `T=2.25`; `DRUKUJ(4.3): Z` | `+4.000` (wydruk bez wiodących spacji); pole wg reguł `I+J+2` = 9 znaków: `␣␣␣+4.000` | [W2 69–70] p / pole w |
| Z2 | tablica `ALFA, X`: `DRUKUJ(10.5): ALFA, X` | wiersze `+0.00000` … `+2.00000`, `+0.05000` … `+1.93821`, …; w druku kropka w wartości `+ .15000` jest błędem druku (powinno `+0.15000`) | [W2 75–77] p (wartości), s (`+ .15000`) |
| Z3 | `SI(X)`: `L = N+2`, `M = 9-N`; `DRUKUJ(L.M): X, R`; `DRUKUJ(10): I` | tabela; skala `N = 2` daje `(4.7)`: `+0.0000000`, `+0.1000000`, … `+2.0000000`; numery wierszy `I` całkowite bez plusa | [W2 83–85] p (wartości); odstępy w druku nieregularne |
| Z4 | równanie różniczkowe: `DRUKUJ(12.2): Y(0)`, `DRUKUJ(14.3): Y(1)`; wydruk dwóch kolumn | `+0.00`/`+0.000`, `+0.05`/`+0.315`, … `-0.066`/`-0.335`, … `+1.00`/`+0.179` | [W2 90, 93] p (wartości) |

Wydruki ZAM-2 mają liczby wyrównane do prawej w polach `I+J+2`, ale odstępy odczytane ze skanu są nieregularne (tabulacja w druku), więc testować wartości i znak.

### 7.10. M22

`DRLICZBE(3:2):A:B:C`, `A=8`, `B=7,2`, `C=-3,14` → (wg druku, odstępy niepewne) `␣␣␣ 8,00␣␣␣ 7,20 ␣␣ -3,14`; wartości `8,00`, `7,20`, `-3,14` (przecinek dziesiętny) [M22 15] [jedno źródło].

---

## 8. Wskazówki dla implementacji

### 8.1. Model wyjścia

- Wyjście jest **ciągiem znaków** (kodów KW6) pisanym do jednego bieżącego urządzenia. Każde zdanie dopisuje znaki za poprzednimi; automatycznych spacji, NL ani separatorów nie ma [pewne: G 112, 139; SB 37–38; W2 152].
- Nowy wiersz: tylko `LINIA n` (`n` × NL), znaki NL w `TEKST WIERSZY` i `DRUKUJ WIERSZ`, oraz NL w danych kodowych. `LINIA 0` = CR bez NL (tester może zapisać `\r`). NL wypisuje się jako `CR LF`; w interpreterze wystarczy `\n` [pewne co do funkcji, wniosek co do kodowania].
- Interpreter nie musi kontrolować długości wiersza wydruku (120 w ZAM-41); G tego nie wymaga [wniosek].
- Dla zgodności z oryginałem **zachować końcowe spacje** pól wykładniczych i `(a1,a2,a3)`; są częścią wydruku (porównywać z `rstrip` tylko tam, gdzie testy to wyraźnie dopuszczają).
- Interpreter musi mieć jedno **wejście** z licznikiem pozycji: strumień znaków z zachowaniem granic wierszy (NL), bo `CZYTAJ` pomija resztę wiersza po zmiennej prostej, a `CZYTAJ WIERSZ` czyta wiersz do NL.

### 8.2. Algorytm formatowania liczb [wniosek z reguł G 111–117]

Dane: `x` (dokładna wartość dziesiętna argumentu), `a1`, `a2`, `a3`. Poniższy algorytm odtwarza **wszystkie** liczbowe przykłady z G 112–117, JL 96–97, 148, 155–157 i SB 42 (sprawdzony programem).

```text
fmt_int(x, a1):                       # DRUKUJ (a1) : x, x całkowite
    n = min(|a1|, 50)
    s = ('-' if x < 0 else ' ') + str(|x|)        # znak, potem cyfry bez zer wiodących
    return s dosunięte w prawo do szerokości n+1  # gdy dłuższe: bez ucinania

fmt_real(x, a1, a2, a3 = brak):       # DRUKUJ (a1,a2[,a3]) : x
    a1 = min(|a1|,50); a2 = min(|a2|,50)
    neg = x < 0
    v   = zaokrąglij |x| do 12 cyfr znaczących (połówka w górę)   # p. 8.3
    r   = zaokrąglij v do a2 miejsc po kropce (połówka w górę)
    ip, fp = część całkowita r bez zer wiodących ('' gdy 0), a2 cyfr ułamka
    szerokość pola W = a1 + a2 + 2         gdy a2 > 0
                       a1 + 1              gdy a2 = 0   (bez kropki)
    def pole(ip, fp):
        gdy a1 ≥ 1 i ip = '' : ip = '0'
        s = ('-' | '+') + ip + ('.' + fp gdy a2 > 0)
        return s dosunięte w prawo do W    # spacje PRZED znakiem

    jeśli len(ip) ≤ a1:                                    # mieści się
        jeśli a3 podane i v ≠ 0 i a3 > 0 i cyfr_znaczących(ip+fp) < a3:   # za mała
            k = najmniejsze k ≥ 1: dla r2 = zaokr(v·10^k, a2) mamy len(ip2) ≤ a1
                                    i cyfr_znaczących(ip2+fp2) ≥ a3
            return pole(ip2, fp2) + wykładnik('E-', k)
        return pole(ip, fp) + (4 spacje gdy a3 podane, inaczej nic)
    w przeciwnym razie:                                    # za duża
        k = najmniejsze k ≥ 1: dla r2 = zaokr(v/10^k, a2) mamy len(ip2) ≤ a1
        return pole(ip2, fp2) + wykładnik('E+', k)

wykładnik(znak, k) = ('E' + znak + str(k)) dopełnione spacjami do 4 znaków   # 'E+2␣', 'E-12'
cyfr_znaczących(s) = długość s po usunięciu zer wiodących
```

Ważne szczegóły [wniosek, zgodny z przykładami]:

1. **Spacje w polu są z lewej, przed znakiem**; znak przylega do pierwszej cyfry (lub do kropki przy `a1 = 0`).
2. W przypadku 3 (mieści się) pole zawsze zajmuje `W` znaków **plus 4 spacje**, gdy podano `a3`; bez `a3` — tylko `W`.
3. Przepełnienie przy `(a1,a2)` (bez `a3`) daje **ten sam sufiks `E+k` (4 znaki)**, mimo że pole 2-parametrowe jest o 4 krótsze (G: „rezerwuje się dodatkowo 4 pozycje”) [G 114].
4. Przy `a3` za mała liczba jest mnożona do **minimalnej** potęgi dającej `≥ a3` cyfr znaczących w mantysie *drukowanej* (cyfry całkowite + `a2` ułamkowych); jednocześnie mantysa musi mieścić się w `a1` cyfrach (zapewnia to `a3 ≤ a1 + a2`).
5. `k` ma 1 albo 2 cyfry; trzycyfrowy wykładnik nie jest opisany (zakres liczb ±77 w potęgach dziesięciu, rozdz. 03).
6. Typ argumentu: dla `(a1)` argument **musi** być całkowity (ułamkowy → błąd), dla `(a1,a2[,a3])` całkowity jest konwertowany do ułamkowego bez zmiany wartości [G 111, 114, 116].

### 8.3. Zaokrąglanie [wniosek, niepewne]

G mówi tylko „następuje zaokrąglenie” [G 113]. Przykłady wymagają **połówki w górę (co do modułu)** dla wartości zapisanych dziesiętnie: `-3.15 → -3.2` przy `a2 = 1`, `9.995 → 10.00` przy `a2 = 2`, `24.789 → 24.79`. Nie można tego uzyskać przez naiwne `round()` na `double` (`3.15` w IEEE ma wartość 3.149999999999999911…, `9.995` — 9.99499999999999921…). Maszyna ma 38-bitową mantysę dwójkową; to, czy `3.15` leży powyżej, czy poniżej wartości dziesiętnej, zależy od jej reprezentacji (obliczenia zmiennoprzecinkowe — rozdz. 03). Dwa sposoby, oba zgodne z przykładami:

- **(a)** zaokrąglić wartość do **12 cyfr znaczących** (G: „sensownych cyfr znaczących w liczbie ułamkowej jest 12” [G 114]), a dopiero potem do `a2` miejsc, połówka w górę — algorytm z p. 8.2;
- **(b)** wierniej: emulować 38-bitową mantysę i drukować cyfry konwersją binarno-dziesiętną maszyny (reguła konwersji nieznana, p. 9).

Zalecenie: (a) dla interpretera; (b) dla emulatora ZAM-41.

### 8.4. Pozostałe wskazówki

- **Lista w `DRUKUJ`/`CZYTAJ`:** rozwijać do ciągu zdań z jednym elementem; parametry `a1…a3` **obliczać przed każdym** wydrukiem (zmienna w parametrze może zmienić się w trakcie listy, jeśli lista zawiera wywołanie funkcji z efektem ubocznym) [wniosek].
- **`DRUKUJ` a typ:** `(a1)` z argumentem ułamkowym i `(a1,a2)` z parametrami ułamkowymi — błąd. Reakcję maszyny G nie podaje; interpreter powinien zatrzymać się z komunikatem [wniosek].
- **Nieopisane przypadki** (p. 9: zera ujemne, `a3` poza zakresem, `a1 = 0`) — sensowna wartość domyślna: `-0` drukować jak `0`, liczbę ujemną zaokrągloną do zera drukować ze znakiem `-` (`-0.00`) tylko jeśli tak wynika z dokładnego porównania z oryginałem; do tego czasu rozstrzygnięcie [niedookreślone].
- **`TEKST`:** pobierać następny wiersz **źródła** (nie wyrażenie); przy rozbieraniu programu nie wolno traktować go jako zdania. Przycinać znaki nieistotne (SP, NUL, CR, FF itd. wg kol. I tabeli KW6) na początku i końcu, wewnątrz zostawiać. Nie dopisywać NL.
- **`TEKST WIERSZY n`:** pobierać `n` następnych wierszy źródła **bez przycinania**, każdy kończyć NL; puste wiersze liczyć.
- **`CZYTAJ`:** czytać tokeny w dwóch trybach: zmienna prosta — pierwsza liczba, reszta wiersza pomijana; blok — liczby do wiersza z `*`, następnie sprawdzić liczbę liczb (`IL`). Komentarz: od litery do `=`, `:` lub NL. Zmienna całkowita ← tylko liczba całkowita; ułamkowa ← całkowita lub ułamkowa.
- **Pamięć bloków:** `CZYTAJ`, `CZYTAJ WIERSZ` i `DRUKUJ WIERSZ` operują na **kolejnych słowach bloku w kolejności przydziału miejsc**; dla `CZYTAJ WIERSZ` brak kontroli rozmiaru (interpreter może sygnalizować błąd zamiast „zamazywać” pamięć, ale to odstępstwo od oryginału) [pewne co do oryginału].
- **Kody znaków:** blok całkowity ze znakami przechowuje kody KW6 (`A`=21, `0`=48, `NL`=58, `SP`=1), nie ASCII. Przy `DRUKUJ WIERSZ` i `CZYTAJ WIERSZ` wymagana jest tablica KW6 (rozdz. 02).
- **`DRUKUJ OKTALNIE`:** liczba całkowita → 8 cyfr oktalnych z `dd.dd.dd.dd`; ułamkowa → 16 cyfr. Ujemną całkowitą drukować jako 24-bitowy wzorzec (reprezentacja: rozdz. 03) [niedookreślone].
- **ZAM-2:** pole `(I)`/`(I.J)` jest **ścisłe**: za mało miejsca → stop z błędem; wydruk liczby ułamkowej zawsze `±` (nawet zero); brak formy wykładniczej, brak `STRONA`; wiersz max 69 znaków; kod znaków dalekopisowy (nie KW6).
- **Testy:** sprawdzać wydruk **bajt po bajcie** (spacje!) na przykładach z p. 7.1–7.4; różnice druku G (p. 2.8) traktować jako błędy autora i testować wg reguł.

---

## 9. Pytania otwarte

1. **`DRUKUJ (4) : 5,17,-241,-4321,100`** [G 112]: wydruk w druku ma spację zamiast `-` przed `4321`. Wg reguły `-4321`. Czy to błąd składu (minus pochłonięty łamaniem wiersza `-` / `4321` w programie?), czy maszyna rzeczywiście drukowałaby spację (np. gdy `-` na końcu wiersza jest łączone w inny sposób)? Test przyjmuje regułę. [sprzeczność]
2. **`DRUKUJ (0,3) : 0.02`** [G 114]: druk `␣+.020`, reguła daje `+.020` (5 znaków). Czy pole przy `a1 = 0` ma dodatkową pozycję, np. na znak oddzielony od kropki? [sprzeczność o 1 znak]
3. **Przykład `TEKST`** [G 123–124]: wydruk `123TO␣␣JEST␣␣TEKST␣1234` nie ma spacji znakowej przed `123`, choć `DRUKUJ (1) : 123` daje `␣123` (a `1234` jako `␣1234` ma ją). Czy pierwsza spacja linii zostaje pochłonięta przez `LINIA` (NL → CR LF → pierwsza kolumna)? W przykładzie `LINIA` + `DRUKUJ (1) : 1234` [G 121] druk **ma** `␣1234` na początku wiersza. [sprzeczność]
4. **Przykład `DRUKUJ WIERSZ`** [G 127]: opis mówi „120 cyfr 1”, a kod `48` oznacza cyfrę `0` (`1` = 49) [G 293–294]. Czy G pomylił kod? Wątpliwość pokrywa się z przykładem `CZYTAJ WIERSZ` [G 135] (`GDY A (I) = 48 ... pierwszą cyfrę 1`). [sprzeczność]
5. **`00.00.00.1100.00.00.02`** [G 139]: zinterpretowano jako konkatenację dwóch liczb całkowitych; można to uznać za błąd druku. Nie ma drugiego przykładu z listą w `DRUKUJ OKTALNIE`, który to potwierdzałby (JL 157 używa `spacja` między wydrukami). [wniosek]
6. **Przykład 4 `CZYTAJ`** [G 132]: układ danych w druku (`B = 7.3` w wierszu `DANE :`) nie pasuje do objaśnienia (`A = 1.2`, `B = 4.4`). Czy `1.2` i `7.3` stały w jednym wierszu? Czy „reszta wiersza po liczbie zmiennej prostej” jest pomijana także wtedy, gdy zawiera drugą liczbę? Według objaśnienia tak. [sprzeczność]
7. **Dane oktalne** [G 136]: `WARTOSC B : 11. 22. 11. 1` ma spacje po kropkach. Czy w liczbie oktalnej spacje są nieistotne (jak w zdaniach) czy rozdzielają liczby (jak w danych dziesiętnych)? Podobnie przy zwykłych danych: czy `1 000` to jedna liczba? G [G 130] mówi, że spacja rozdziela, więc nie. [niedookreślone]
8. **Token liczby** w `CZYTAJ`: co kończy liczbę (spacja, NL, każdy znak niebędący częścią liczby)? Czy `1.5E` itp. są błędem (`BC`)? Czy liczba całkowita w danych ma ograniczenie 8 388 607 (zob. rozdz. 03)? Dla `CCC` G podaje regułę „do pierwszego znaku nienależącego do liczby” [G 313]. [niedookreślone]
9. **Znak zera i ujemne zero**: `DRUKUJ (3) : 0` i `-0` całkowite (G dopuszcza `-0` jako literał [G 23]); `DRUKUJ (3,2) : -0.002` → `-0.00` czy `+0.00`? W ZAM-2: „0 lub -0 w zależności od znaku” [W2 148]. [niedookreślone]
10. **Zaokrąglanie**: połówka w górę po dziesiętnym 12-cyfrowym obcięciu (p. 8.3) to hipoteza. Prawdziwe zachowanie zależy od binarnego przybliżenia wartości (38-bitowa mantysa) i metody konwersji. Brak przykładu wartości w połowie, który rozstrzygałby `-3.15` na `-3.1` lub `-3.2` przy innej reprezentacji. [niedookreślone]
11. **Cyfry znaczące >12**: „sensownych cyfr znaczących jest 12” [G 114]. Co wypisuje maszyna dalej (zera, śmieci z konwersji)? Dla `(20,20)` itd. Wydruki JL z 11 cyframi (`+51199993.597`) nie odpowiadają na to. [niedookreślone]
12. **`a1 = 0` przy `DRUKUJ (a1)`** (całkowite; G wymaga 1–50), `a1 = 0` przy `a2 = 0` (niedozwolone), `a3` poza `0 ≤ a3 ≤ a1+a2` i `a3 ≤ 12`, `a1`/`a2` ujemne (stałoprzecinkowe — G dopuszcza „od zera do 50”, znaku nie komentuje): brak opisu zachowania (błąd? korekta?). W Dodatku H jedynie `PC`. [niedookreślone]
13. **Przepełnienie przy `a1 = 0`**: dla `DRUKUJ (0,3) : 12.5` algorytm da `+.125E+2␣` (mantysa < 1); brak przykładu. [wniosek]
14. **Wykładnik trzycyfrowy** i `a2` bardzo duże: mantysa o `a3` cyfrach przy bardzo małych liczbach; zakres do 10^±77, ale `k` może przekroczyć 99 przy dużych `a3`? Pole wykładnika ma 4 znaki z 1–2 cyframi. [niedookreślone]
15. **Rozbieżności SB ↔ G**: plus przed całkowitymi (`N = +127` w SB), długość pola wykładniczego (`+8` w SB), „dwie spacje” po wykładniku w SB (G: pole 4 znaki). Przyjęto G, bo zgadza się z JL i wydrukami. [sprzeczność]
16. **JL 8.2.29**: rysunek `22.53` przy `(3.4)` z pustymi komórkami zamiast zer (JL 96); wydruki JL (p. 7.4) pokazują zera. [wniosek: schemat]
17. **Odpowiedź na brak danych**: `BK`/`NC`/`NU` kończą program (przyczyna 62). Co dzieje się przy brakującej gwiazdce *wewnątrz* bloku danych, gdy dane się kończą (ale nie ma więcej poleceń `CZYTAJ`)? [niedookreślone]
18. **Znaki spoza KW6 w `TEKST`**: małe litery, polskie litery, `;` (niedozwolony w zdaniach, ale tekst nie jest zdaniem). Przykłady G używają `Ż`, `Ą` w komentarzach i tekście (np. `TU NIE PISALISMY GWIAZDKI GDYŻ …` w danych [G 131]) — pewnie w druku maszynowym, nie w oryginalnym programie. [niedookreślone]
19. **Funkcja `SEL`/`DOL` a stan bieżącego urządzenia**: gdzie kończy się wydruk po zmianie urządzenia (osobne wiersze?). G tego nie opisuje; w interpreterze jedno wyjście wystarczy. [wniosek]
20. **Układ wydruku końcowego** (komunikaty `PRZYCZYNA ZAKONCZENIA…`, `SLOWNIK ETYKIET`, `POST MORTEM`, nagłówek `ZAM 41 - SO 141…`) pojawiający się w wydrukach JL nie należy do zdań we/wy; opisuje rozdz. 10.
21. **ZAM-2**: zachowanie maszyny przy zbyt małym polu (`stop z błędem`) bez kodu błędu; format `(L.M)` ze zmiennymi `L`, `M` (W2 83) — odstępy w wydruku nie pozwalają potwierdzić szerokości `L+1` przed kropką (`L = 4` daje w druku 2–3 spacje; odstępy odczytane ze skośnego skanu są przybliżone). [niedookreślone]
