# 06. Deklaracje, bloki, tablice i pamięć

Rozdział opisuje nazwy i zmienne proste, deklaracje `CALKOWITE`, `BLOK`, `TABLICA`, `TABLICA OKTALNA`, `STRUKTURA` oraz sposób, w jaki translator rezerwuje pamięć i układa w niej elementy bloków. To rozdział o **modelu pamięci**, na którym stoi interpreter: od niego zależy, co znaczy `A(1,2)`, jak duży jest blok i co się dzieje po przekroczeniu zakresu indeksu.

Źródła główne:

- **ZAM-41:** G (PDF 32–38 pojęcia, PDF 64–83 deklaracje, PDF 244–245 mapa pamięci, PDF 378–381 błędy translacji, PDF 387–390 błędy wykonania), uzupełniająco SB, JL.
- **ZAM-2:** W2 (PDF 99–102, 116–121 oraz gramatyka PDF 190, 196–198), C1 (PDF 33–34, 49–51; dalszy ciąg deklaracji tylko w notatkach niepełnych `cz1_b.md`).
- **M22:** M22 (PDF 14, 31, 36–40).

Rozdziały sąsiednie: reprezentacja liczb i skale ZAM-2 są w [03](03-liczby-i-arytmetyka.md); wyrażenia (indeksy jako wyrażenia całkowite) w [04](04-wyrazenia.md); zdania sterujące, etykiety i zdanie przypisujące wielokrotne `A(=I)=…` w [05](05-zdania.md); `CZYTAJ` bloków w [07](07-wejscie-wyjscie.md) §4; bloki formalne w podprogramach w 08-podprogramy-i-rozdzialy.md (pisany równolegle); czołówka (`PAO`, `BEBEN`, `MINIMALIZUJ`) w 10-system-translator.md.

Oznaczenia: „słowo” to słowo krótkie maszyny (ZAM-41: 24 bity), „miejsce pamięci” to jedno takie słowo; więcej w [03](03-liczby-i-arytmetyka.md) §1.

---

## 1. Nazwy i zmienne proste

### 1.1. Definicja nazwy

ZAM-41 [G 32] [pewne]:

> „Nazwa - jest to ciąg liter i cyfr, którego pierwszym znakiem jest litera. Ciąg powinien zawierać co najmniej jeden znak. Maksymalna długość nazwy zależy tylko od tego czy zmieści się ona w jednym wierszu.”

Nazwa może oznaczać: zmienną prostą, blok lub zmienną indeksowaną, tablicę, funkcję definiowaną, podprogram, funkcję języka [G 32].

ZAM-2 [W2 101; gramatyka W2 197, def. 54] [pewne]: „Ciąg liter, cyfr i spacji, rozpoczynający się od litery”. Gramatyka: `<nazwa,54> ::= <litera> | <nazwa><litera> | <nazwa><cyfra>` (bez spacji, bo spacje nie są składnikiem nazwy, tylko dozwolonym odstępem).

Spacje wewnątrz nazwy są nieistotne [pewne]: `ALF A` ≡ `ALFA` [G 33]; „Dwie zmienne języka SAKO są traktowane jako identyczne, jeśli ich pierwsze cztery znaki, nie licząc spacji, są identyczne” [W2 101]; `A1 7 B` jest poprawną zmienną [G 33]; `R MALE` i `R MACIERZY` różnią się czwartym znakiem (L i C) [W2 101].

Alfabet nazw to litery łacińskie A–Z i cyfry 0–9 [W2 198 def. 62; G 32]. Druki W2 i JL piszą słowa kluczowe z polskimi znakami (`CAŁKOWITE`, `ROZDZIAŁ`, `SKALA DZIESIĘTNA`), ale kod wejściowy (dalekopis, KW6) ich nie ma; w kodzie programów występują formy bez ogonków (`CALKOWITE`, `ROZDZIAL`) [wniosek; notatki `cz1_b.md`: „bez polskich ogonków w słowach kluczowych”]. Nazwy z polskimi literami nie występują w żadnym przykładzie.

### 1.2. Ile znaków jest znaczących

| Rodzaj nazwy | Znaczące znaki | Źródło | Pewność |
|---|---|---|---|
| zmienna prosta | 4 | [G 32; JL 78; W2 101] | [pewne] |
| zmienna indeksowana, blok, tablica | 4 | [G 32; W2 102] | [pewne] |
| funkcja definiowana | 3 | [G 32; SB 25; W2 105] | [pewne] |
| podprogram | 3 | [G 32; W2 115] | [pewne] |
| funkcja języka | 3 | [G 32] | [pewne] |
| etykieta (ZAM-41) / numer (ZAM-2) | 4 | [G 42; W2 102] | [pewne] (opis w [05](05-zdania.md) §1.3) |

Cytat [G 32]: „Jeżeli nazwa oznacza zmienną prostą, zmienną indeksowaną lub blok albo tablicę i jeżeli składa się z więcej niż czterech znaków to tylko pierwsze cztery z nich będą brane pod uwagę, a pozostałe zostaną pominięte. Jeżeli nazwa oznacza funkcję definiowaną, podprogram lub funkcję języka i składa się z więcej niż trzech znaków to tylko pierwsze trzy będą brane pod uwagę.”

Przykłady z druku [G 33; JL 78; SB 51]: `ALFABET` ≡ `ALFA`, `PIES` ≡ `PIESEK`, `WARIANCJA` ≡ `WARIANCJA`.

Etykiety zaczynają się od cyfry, a nazwy od litery, więc etykieta nigdy nie koliduje z nazwą zmiennej [wniosek z G 32, 42]. Etykiety w programie głównym i podprogramach mogą się powtarzać [G 193]. W M22 etykieta to nazwa zaczynająca się od litery innej niż `F` i kończąca się `)` [M22 16], a nazwy podprogramów zaczynają się od `F`; nazwa programu ma rozpoznawane 6 znaków (wiersz o nagłówku programu `F13:C(30)` [M22 12, 28]); dla zmiennych M22 liczby znaków nie podaje [niewiadoma].

### 1.3. Znaki niedozwolone

Błędne zmienne proste [G 34] [pewne]: `A.B` (zawiera kropkę), `8AB` (zaczyna się od cyfry). W2 [101]: nie są zmiennymi `A.B3`, `C/8` (poza literami i cyframi są inne znaki) oraz `8DF`, `3H8` (zaczynają się od cyfry). JL [78]: `1Z`, `2BW`.

### 1.4. Kolizje nazw i zakres ważności

- „Nazwy w tym samym zakresie ważności, powinny być różne” [G 32] [pewne]. Konkretny sens: dwie różne rzeczy (zmienna prosta, blok, tablica, funkcja definiowana) nie mogą mieć nazw o tych samych znaczących znakach. Zmienna `ALFA` i blok `ALFB` są różne, ale `ALFA` i `ALFABET` to ta sama nazwa.
- **Zakres ważności** to program główny albo jeden podprogram. Deklaracje (`CALKOWITE`, `BLOK`, `TABLICA`, `STRUKTURA`) obowiązują osobno w każdym z nich: „wszystkie informacje dotyczące nazw … muszą występować w każdym podprogramie i programie głównym oddzielnie. Jedynymi wspólnymi nazwami występującymi w całym programie są nazwy aktualnych funkcji języka lub podprogramów” [G 193] [pewne]. W ZAM-2 deklaracja `CALKOWITE` traci ważność przy przejściu między rozdziałami, z programu głównego do podprogramu i między podprogramami [W2 121] [pewne]; zmienne w różnych rozdziałach są niezależne [W2 101].
- Nazwy formalne podprogramu muszą być różne od nazw aktualnych w tym podprogramie [G 193].
- **Kolizje wykrywane przez translator** (ZAM-41) [G 381–382, błędy 77, 78, 101; SB 96 (błąd 78)]:
  - 77: „Nazwa tablicy użyta w zdaniu TABLICA była już użyta w programie”;
  - 78: „Wcześniej wystąpiła nazwa, która obecnie jest deklarowana jako blok” (SB: „Powtarza się nazwa bloku”);
  - 101: „Nazwa podprogramu jest identyczna z nazwą funkcji języka”.
- Ten sam wniosek wprost: „Nazwa tablicy nie może być taka sama jak nazwa bloku” [G 39]; błędny przykład [G 68]:

  ```
  A = 7.7        (wcześniej użyto zmiennej A, a następnie zadeklarowano ją jako blok)
  BLOK (3) : A
  ```
- Nazwa funkcji definiowanej musi być różna od nazwy bloku i od nazwy funkcji języka [G 39]. W ZAM-2: „Trzy pierwsze znaki nazwy funkcji definiowanej nie mogą pokrywać się z trzema pierwszymi literami funkcji języka” [W2 105]. Nowy translator ZAM-41 ma więcej funkcji języka niż ZAM-2, więc stare podprogramy o tych samych nazwach „będą błędnie tłumaczone” [G 327, Dodatek C, pkt i].

### 1.5. Nazwy zastrzeżone

„Uwaga: zwroty SAKO-wskie nie są słowami zastrzeżonymi” [G 32] [pewne, ZAM-41]. Zmienna może więc nazywać się `STOP` albo `GDY`, a o rodzaju wiersza decyduje składnia zdania. Wyjątek dotyczy tylko nazw, które muszą być odróżnialne od funkcji (patrz wyżej: 3 pierwsze znaki dla funkcji definiowanych i podprogramów). Zmienna prosta o nazwie funkcji języka (np. `SIN`) nie jest w G wprost wykluczona; rozróżnia ją nawias po nazwie [wniosek].

W M22 jest odwrotnie: istnieje lista 38 słów zastrzeżonych (`ABS … WYJSCIE`) [M22 46–48].

### 1.6. Zmienne proste, deklarowanie niejawne

- Zmienna prosta to symbol miejsca pamięci o wartości bieżącej [G 32]. Typów jest dwa: całkowita („krótka”, 1 miejsce) i ułamkowa („długa”, 2 miejsca) [G 33] [pewne].
- **Deklarowanie niejawne:** „Jeżeli zmienna prosta jest wymieniona na liście parametrów zdania CALKOWITE to będzie traktowana jako całkowita. Pozostałe zmienne proste występujące w programie będą zmiennymi ułamkowymi (zmiennych ułamkowych nie trzeba deklarować)” [G 33] [pewne]. To samo w ZAM-2: wszystko poza listą `CAŁKOWITE` jest ułamkowe [W2 121; C1 notatki] [pewne].
- **Brak deklaracji `BLOK (0)` dla zmiennych prostych:** „Pierwsze wystąpienie zmiennej prostej w programie powoduje przydzielenie dla niej miejsca w pamięci maszyny” [G 67] [pewne]. Odpowiednio w SB (§30): `BLOK (0) : A,B,C` „rezerwujemy po jednym miejscu” [SB 90] — to jest dopuszczalna, ale niekonieczna deklaracja.
- **Zmienna bez wartości:** „Wszystkie zmienne w wyrażeniu muszą mieć nadane wartości … W przeciwnym przypadku działanie będzie wykonywane na wartościach przypadkowych znajdujących się w pamięci maszyny” [G 58] [pewne]. Interpreter może przyjąć zero, ale oryginał nie gwarantuje niczego (patrz P3). Błąd wykonania `PC` („Liczba drukowana nie jest ułamkową, prawdopodobnie zmienna drukowana nie otrzymała wartości”) i `AL`, `AX` itp. („prawdopodobnie wartość argumentu nie została określona”) wynikają właśnie z tego, że niezainicjowane słowo nie jest liczbą znormalizowaną [G 387–389] [wniosek].
- **Zmienna prosta o nazwie bloku:** „zmienna prosta o tej samej nazwie co blok będzie utożsamiana z pierwszym elementem odpowiedniego bloku”; `A` ≡ `A(0,…,0)` [G 38] [pewne] — z wyjątkiem bloków formalnych podprogramów (tam pełna lista indeksów jest obowiązkowa; błąd translacji 37: „Element bloku formalnego wystąpił bez indeksów” [G 380; G 195]).

---

## 2. `CALKOWITE`

### 2.1. Postać

ZAM-41 [G 64] [pewne]:

```
CALKOWITE : a1, a2, ..., an
```

Elementy listy: nazwa zmiennej prostej; nazwa bloku (lub tablicy) „poprzedzona gwiazdką”; nazwa funkcji definiowanej z parą nawiasów `F ( )`. „Lista może być przenoszona” (znak `-` na końcu wiersza). Przykłady poprawne [G 64–65]:

```
CALKOWITE : I,I2, * A, F ( ), MAT
CALKOWITE : A1,A2,A3, -
            B1,K,L, -
            Z
```

ZAM-2 [W2 121; gramatyka W2 190 def. 6; C1 notatki] [pewne]:

```
CAŁKOWITE : lista        (lista: zmienne, nazwy bloków (z *), nazwy podprogramów (z ( ))
```

Przykłady: `CAŁKOWITE : A, GAMMA, X3` i `CAŁKOWITE : L, L1, *K2, TRY( )`. Gramatyka: `CAŁKOWITE: ⟦[ - (KL)] { [*]<nazwa> | <nazwa> ( ) }⟧`. Dwukropek oddziela słowo `CAŁKOWITE` od listy.

### 2.2. Znaczenie

- „Deklaracja CALKOWITE nie tworzy programu wynikowego, a tylko informuje translator, że zmienna, funkcja, bloki lub tablice, których nazwy zostały wymienione na liście są całkowite. Dotyczy to tylko tych nazw, które pojawią się w dalszej części programu” [G 64] [pewne].
- „Deklaracja CALKOWITE nie powoduje rezerwacji miejsc dla zmiennych, kolejność nazw na liście jest nieistotna i gwiazdka przed nazwą jest nieistotna” [G 64] [pewne].
- Wszystko, czego nie wymieniono, jest ułamkowe (poza funkcjami języka, których typ jest stały) [G 64] [pewne].
- W bloku wszystkie elementy mają jeden typ („albo wszystkie muszą być całkowite albo też wszystkie muszą być ułamkowe”) [G 35] [pewne]. Typ funkcji definiowanej zależy od tego, czy jej nazwa jest na liście [G 39].

### 2.3. Zasięg i kolejność względem użycia

- **Kolejność:** deklaracja musi poprzedzać użycie. „Deklaracja musi poprzedzać użycie, późniejsza zmiana typu nie przelicza wartości” — błędny przykład [G 65]:

  ```
  Z = 5               ta zmienna Z jest traktowana jako ułamkowa
  CALKOWITE : Z,M
  M = Z + 2           (a tu jest już uważana jako całkowita i przy liczeniu wartości
                       wyrażenia Z+2 wartość zmiennej Z jako całkowitej nie będzie
                       równa 5, gdyż automatyczna zamiana typów nie nastąpi)
  ```

  Wniosek dla interpretera: typ jest własnością *miejsca w tekście programu* (statyczną), a nie wartości. Po `CALKOWITE : Z` zmienna `Z` to inna wielkość w pamięci niż poprzednio użyta ułamkowa `Z`; translator przypisze jej 1 słowo [wniosek z G 65]. Nie jest to w G nazwane błędem translacji, tylko błędem programisty.
- **Bloki całkowite:** blok jest całkowity, gdy `CALKOWITE` z jego nazwą poprzedza zdanie `BLOK` [G 67] [pewne].
- **Zalecenie:** „deklaracja CALKOWITE występowała jako pierwsza” w programie [G 64]; w ZAM-41 zdania `BLOK` bezpośrednio po `CALKOWITE` [G 67]; w JL: „pisana na początku rozdziału programu” [JL 85].
- **Zasięg:** program główny albo podprogram; deklaracja nie przenosi się przez granicę [G 193; W2 121] [pewne]. Dla całkowitej funkcji definiowanej deklaracja musi wystąpić w każdym podprogramie, w którym funkcję użyto [G 193] [pewne]. Zmienne formalne podprogramu deklaruje się tą samą listą, „nazwy formalne mogą być przemieszane z nazwami aktualnymi” [G 194].
- **Zabronione:** pojedyncze zmienne indeksowane. `CALKOWITE : A (7)` — „pojedynczych zmiennych indeksowanych nie wolno deklarować” [G 65] [pewne].
- **Typ elementu bloku całkowitego** to liczba całkowita w jednym słowie; dane w tablicach całkowitych i dane `CZYTAJ` muszą być bez kropki [G 73; SB 36].

### 2.4. Bloki całkowite — skrót

| Co | Ułamkowy | Całkowity |
|---|---|---|
| deklaracja | brak na liście `CALKOWITE` | nazwa na liście `CALKOWITE` przed `BLOK`/`TABLICA` |
| miejsc na element (ZAM-41) | 2 | 1 |
| dane w `TABLICA` | liczby ułamkowe lub całkowite (całkowite jak z kropką) | wyłącznie całkowite [G 73] |
| `TABLICA OKTALNA` | oktalne krótkie lub długie [G 76] | wyłącznie krótkie [G 76] |

### 2.5. Limit liczby zmiennych całkowitych

Translator ZAM-41 ma stały limit: błąd 71 — „W tłumaczonym rozdziale użyto zbyt dużo zmiennych całkowitych, dalsze zmienne całkowite będą uznawane jako ułamkowe, translacja przebiega dalej” [G 380]; SB: „BLAD 71. Użyto zbyt dużo zmiennych całkowitych” [SB 97]. Wartość limitu nie jest podana [niewiadoma, P7]. W interpreterze, który nie ma tablicy typów o stałym rozmiarze, limit można zignorować; byłoby to rozszerzenie.

---

## 3. `BLOK`

### 3.1. Postać

ZAM-41 [G 66] [pewne]:

```
BLOK ( a1, a2, ..., an ) : b1, ..., bm
```

- `a1…an` — lista zakresów indeksów, ujęta w nawiasy okrągłe; „Elementem listy zakresów indeksów może być liczba całkowita dodatnia lub zero, lub wyrażenie arytmetyczne, w którego skład wchodzą liczby całkowite i dopuszcza się tylko trzy działania (+, -, ◊) oraz nawiasy okrągłe”.
- `b1…bm` — nazwy bloków, oddzielone od listy zakresów dwukropkiem; lista nazw może być przenoszona.

ZAM-2 [W2 116; C1 49; gramatyka W2 190] [pewne]:

```
BLOK (n, m, ..., k) : lista        (n, m, ..., k — liczby naturalne)
```

Gramatyka: `BLOK(⟦<całkowita,56>⟧) : ⟦[ - (KL)] <nazwa>⟧`, gdzie `<całkowita,56>` to ciąg od 1 do 5 cyfr dziesiętnych bez znaku [W2 198]. W ZAM-2 zakres jest więc **literalną stałą 0–99999**, bez wyrażeń i bez znaku (patrz §3.4).

Przykłady ZAM-2 [W2 116]: `BLOK (15) : A, B`, `BLOK (3, 8) : ALFA, G2`, `BLOK (2, 2, 2, 5, 3) : CX2`.

### 3.2. `BLOK (n)` ma n+1 elementów — indeksy od 0

**Odpowiedź: n+1. Indeksy biegną od 0 do n włącznie.** [pewne, ZAM-41, ZAM-2]

- G [35]: „Zakres indeksu w bloku jest to maksymalna wartość jaką może przyjąć dany indeks. Dolna granica indeksu jest zawsze zerem. Wymiar indeksu … jest równy zakresowi indeksu plus 1.” Rozmiar bloku = iloczyn wymiarów [G 36].
- G [66]: „Podaje zakresy każdego z indeksów (ai) oraz wymiary (ai+1)”; ilość elementów `k = (a1+1) × (a2+1) × … × (an+1)`; miejsc pamięci: `k` dla całkowitego, `2k` dla ułamkowego.
- G [67], przykład: `BLOK(7+2,2): K` — „blok K jest dwuindeksowy o zakresach indeksów 9 i 2 o wymiarach 10 × 3, składa się z 10 × 3 = 30 elementów i zajmuje 10 × 3 × 2 = 60 miejsc pamięci”.
- G [36]: blok `A` z indeksem o zakresie 3 ma wymiar 4 i rozmiar 4 (`A(0)…A(3)`).
- JL [74]: `BLOK (5) : A` — „Liczba miejsc /komórek/ pamięci potrzebnych do przechowania elementów bloku wynosi 6, gdyż miejsca liczymy od zera”. `BLOK (3,2) : W` ma wymiary 4 × 3 [JL 76].
- SB [57]: `BLOK (2,3) : A` rezerwuje „(2+1)×(3+1)=12 komórek”; SB [89–90]: `BLOK (0) : A,B,C` po jednym miejscu.
- W2 [117]: `BLOK (99) : B, C` „rezerwuje 100 + 100 = 200 miejsc”; C1 [50] tak samo.

**Terminologia W2 nie zgadza się z G [sprzeczność terminologiczna, praktyka zgodna].** W2 [99] definiuje „zakres” indeksu jako *liczbę* wartości od zera („Każdy element wektora jest opatrzony jednym indeksem, którego zakres jest tutaj równy 40”; macierz 3×4 ma „zakresy 3 i 4”), a we wzorze na położenie elementu `d_i` to właśnie te „zakresy” [W2 100]. W G zakres to maksymalny indeks (wartość o 1 mniejsza), a `d_i` to „wymiar”. Wzór jest ten sam (§3.6), zmienia się tylko nazwa liczby. Natomiast w deklaracjach W2 postępuje jak G: `BLOK (99) : B, C` daje 100 elementów każdy [W2 117], `TABLICA (6) : DZETA` ma 7 liczb, a `TABLICA OKTALNA (5) : ALFA` ma 6 słów [W2 119–120] [pewne], więc parametr deklaracji to największy indeks.

M22 jest odwrotne [M22 31, 39–40]: `F14:A(20)` rezerwuje „20 kolejnych komórek: A(0), A(1), …, A(19)”; `STRUKTURA U(3:3)` to 3×3; `F18:A 12` + `STRUKTURA A(2:2:3)` = 12 komórek (2×2×3). W M22 parametr to **liczba** komórek (patrz §8.3).

### 3.3. Liczba wymiarów

- G [35]: „Z praktycznego punktu widzenia ilość indeksów jest nieograniczona”. JL [74]: „W praktyce rzadko używamy bloków większych od trójwymiarowych, aczkolwiek w SAKO można posługiwać się blokami o dowolnych wymiarach”; „liczba indeksów jest ograniczona tylko pojemnością pamięci maszyny” [JL 77]. W2 [99]: „dowolna liczba wymiarów” (przykład 5-wymiarowy: `BLOK (2, 2, 2, 5, 3) : CX2` [W2 116]).
- Praktyczne ograniczenie to długość wiersza deklaracji (120 znaków w ZAM-41, błąd 1 [G 378]; SB: 128 [SB 96], por. [07](07-wejscie-wyjscie.md) §1.3) [wniosek]. Zakres 0 dla zbędnych wymiarów jest dopuszczalny [G 66].

### 3.4. Wymiary: stałe czy wyrażenia

- **ZAM-41:** wyrażenie arytmetyczne całkowite zbudowane wyłącznie z liczb całkowitych (stałych), `+`, `-`, `◊` i nawiasów [G 66]. Wartość jest liczona w czasie translacji: „Deklaracja BLOK powoduje ustalenie zakresów indeksów statycznie (w czasie translacji) i nie tworzy elementu programu wynikowego” [G 80] [pewne]. Zmienne, liczby ułamkowe, dzielenie i potęga są wykluczone: `BLOK (I,6, 0.3) : C` — „pierwszy zakres indeksu jest zmienną a nie liczbą całkowitą, trzeci zakres jest ułamkowy”; `BLOK (-7) : B` — „zakres indeksu jest ujemny” [G 68]. Przykłady poprawne ze stałymi wyrażeniami: `BLOK(7+2,2)` [G 67], `BLOK (24-1) : A` [G 83]. Wyrażenie dające wynik ujemny jest błędne tak samo jak `-7` [wniosek].
- **Wymiary dynamiczne** daje `STRUKTURA` (§5), nie `BLOK`.
- **ZAM-2:** tylko stałe `<całkowita,56>`, tj. 1–5 cyfr [W2 198]; tekst mówi „liczby naturalne” [W2 116]. Wyrażeń nie ma [pewne, z gramatyki]. Czy `0` jest dopuszczalne, W2 nie mówi wprost, ale `<całkowita>` dopuszcza `0` [wniosek].
- Dopuszczalny rozmiar: błąd translacji 21 — „Zbyt dużo miejsc zajmuje zdanie BLOK lub TABLICA” [G 379; SB 96]. Granica nie jest podana (P7).

### 3.5. Lista nazw i kolejność rezerwacji

„Z punktu widzenia translatora zdanie BLOK z m elementami na liście nazw bloków jest równoważne m kolejno napisanym zdaniom BLOK, z których każde ma taką samą listę zakresów indeksów i tylko jedną nazwę” [G 68] [pewne]. Typy w jednym zdaniu mogą być mieszane (blok całkowity i ułamkowy) [G 67]. Dla różnych zakresów lub liczby indeksów potrzebne są różne zdania `BLOK` [G 67]. Szczegóły przydziału pamięci w §6.

### 3.6. Układ elementów w pamięci: wierszami

Elementy bloku leżą w kolejnych miejscach pamięci, bez luk; „z większymi wartościami indeksów związane są pamięci o większych adresach”; dla dwóch indeksów kolejność jest **wierszami** (ostatni indeks zmienia się najszybciej) [G 36–37] [pewne]:

```
B (0,0) B (0,1) B(0,2) B(0,3) B(0,4)
B (1,0) B (1,1) B(1,2) B(1,3) B(1,4)
B (2,0) B (2,1) B(2,2) B(2,3) B(2,4)        (blok 3 x 5 = 15 miejsc)
```

Dla `C` z zakresami 1,2,3 (wymiary 2,3,4) jest 24 elementów, po `C(0,0,3)` następuje `C(0,1,0)`, po `C(0,2,3)` — `C(1,0,0)` [G 37].

**Wzór (1)** [G 37; W2 100] [pewne]: dla bloku o wymiarach `d_1, …, d_n` element `A(I1,…,In)` ma położenie (numer od zera, licząc elementami) względem początku bloku

```
k = (...((I1·d2 + I2)·d3 + I3)·d4 + ...)·dn + In
```

Liczba elementów `W = d_1 · d_2 · … · d_n`. Adres słowa pierwszego słowa elementu to `adres_bloku + k·w`, gdzie `w` to 1 (całkowity) lub 2 (ułamkowy) [wniosek z G 36, 66]. „Znajomość kolejności rozmieszczenia elementów w bloku jest ważna w przypadku przygotowywania danych, które są wprowadzane liniowo” [G 37] — czyli `CZYTAJ : *A` i dane `TABLICA` wypełniają blok w tej kolejności [G 37; W2 100; SB 56–58; JL 74].

Przykład z W2 [100]: blok 4-wymiarowy o „zakresach” (czyli wymiarach) 3, 2, 4, 5: element `1,1,2,4` ma numer `((1·2+1)·4+2)·5+4 = 74`.
**Błąd druku:** tekst podaje indeksy `1, 2, 2, 4`, ale oblicza dla `1, 1, 2, 4` (obraz strony [W2 100] potwierdza „1, 2, 2, 4”). Dla `1,2,2,4` wzór daje 94, a indeks drugi 2 byłby poza zakresem (wymiar 2) [sprzeczność w druku; obliczenie w tekście poprawne dla (1,1,2,4)].

### 3.7. Indeksowanie

- **Indeks to wyrażenie arytmetyczne o wartości całkowitej** [G 38] [pewne]: „Ogólnie, indeksem może być wyrażenie arytmetyczne o wartości całkowitej … Indeksy oddziela się od siebie przecinkami.” Poprawne: `C`, `A (ALA)` (`ALA` całkowita), `RAK(I,J+7)` (`I` i `J` całkowite) [G 38].
- W ZAM-2: indeksami mogą być tylko „liczby całkowite nieujemne”, „zmienne proste lub indeksowane o wartościach całkowitych nieujemnych” i „wyrażenia arytmetyczne o wartościach całkowitych nieujemnych” [W2 102; C1 37] [pewne]. Gramatyka: `<zmienna> ::= <nazwa> [( ⟦<wyr. arytm.>⟧ )]` [W2 195 def. 32].
- **Indeks ułamkowy** jest błędem: `A(1.3)` — „indeks jest ułamkowy” [G 38]; typ wyrażenia „ułamkowy, a powinien być całkowity” to błąd translacji 30 [G 379]. Zaokrąglania ułamkowego indeksu źródła nie przewidują [wniosek]; `K(I)` z `I` ułamkowym w ogóle nie przechodzi translacji, bo typ jest znany statycznie.
- **Indeks ujemny:** `A(1-7)` — „indeks jest mniejszy od zera” [G 38]. W czasie wykonania ujemny indeks nie jest sprawdzany (§3.8) [wniosek]; źródła nie mówią, czy translator wykrywa stałe wyrażenie ujemne.
- **Liczba indeksów:** „nie większa niż ilość indeksów zadeklarowana przy opisie bloku” [G 38]; błąd 24 „Niewłaściwa ilość indeksów zmiennej indeksowanej” [G 379; SB 96]. Mniej indeksów niż wymiarów jest dopuszczalne: „ponieważ względne położenie elementu wewnątrz bloku jest obliczane według wzoru 1, to w ogólnym przypadku opuszczenie indeksu zmiennej indeksowanej nie jest równoważne zerowej wartości tego indeksu” [G 38]. [wniosek] sens: przy `m < n` indeksach wzór (1) stosuje się do `m` podanych indeksów z pierwszymi `d_1…d_m`, bez dopełniania zerami. Np. w bloku 3×4 `A(1)` oznacza element o numerze 1 (`A(0,1)`), a nie `A(1,0)`. Źródło nie ilustruje tego przykładem (jedno zdanie, bez przykładu) [wniosek].
- **Pominięcie wszystkich indeksów:** tylko jeśli wszystkie są zerami i blok nie jest formalny: `C` ≡ `C(0,0,0)` [G 38] [pewne]. „Skrócony zapis nie tylko daje oszczędności w pisaniu, ale także upraszcza program wynikowy.”
- Zmienne indeksowane wymagają wcześniejszej deklaracji `BLOK`/`STRUKTURA`/`TABLICA`/`TABLICA OKTALNA` [W2 102; G 80]; brak deklaracji to błędy translacji 33 („Niezadeklarowany BLOK lub STRUKTURA”) lub 98 („Brak deklaracji BLOK lub PODPROGRAM”) [G 380–381; SB 96–97].

### 3.8. Kontrola zakresu indeksów

**Brak.** „W języku SAKO, przy obliczaniu wartości indeksów i położenia zmiennej indeksowanej w bloku, nie jest kontrolowane przekroczenie zakresów” [G 70] [pewne, ZAM-41]. Skutek:

- `L(2,2)` ma tę samą wartość co `K(2)`, a `L(1,3)` co `K(0)` (przykład z rys. 6, §6.3) [G 70];
- przypisanie `K(4) = 12.1` niszczy całkowite `J(0)` i `J(1)` [G 70];
- indeks poza blokiem trafia w sąsiedni blok albo poza pole zmiennych.

W Dodatku H (błędy wykonania) **nie ma** żadnego błędu typu „indeks poza zakresem” [G 387–390] [pewne, na podstawie braku w liście]. Jedyne błędy związane z blokami to `IL` (liczba danych `CZYTAJ` niezgodna z liczbą elementów) i `PA` (za mało pamięci operacyjnej na program). Przy zbyt dużej ilości danych `CZYTAJ` „może nastąpić przekroczenie zakresu pamięci operacyjnej i przerwanie pracy programu z sygnalizacją systemową informującą o wykonaniu nielegalnego rozkazu maszyny” [G 388].

ZAM-2: dokument nie opisuje kontroli zakresu ani błędu z tym związanego [W2 116–118; brak w W2] [niewiadoma, P4].

### 3.9. Odwołanie do całego bloku

Gwiazdka przed nazwą oznacza blok jako całość (a nie zmienną prostą o tej nazwie), w miejscach, gdzie z kontekstu nie wiadomo, czy to blok:

| Kontekst | Postać | Źródło |
|---|---|---|
| lista `CALKOWITE` | `* A` (gwiazdka „nieistotna”) | [G 64] |
| lista `CZYTAJ`, `PISZ NA BEBEN`, `CZYTAJ Z BEBNA` | `CZYTAJ : *A`, `PISZ NA BEBEN OD I : A,*B` | [G 330 (Dodatek D); SB 51; W2 111]; patrz [07](07-wejscie-wyjscie.md) §4 |
| argumenty i wyniki podprogramu | `*B` | [W2 115; G 194] |
| argument funkcji `ADR`, `ELM` | **bez** gwiazdki: „Nazwa nie może być poprzedzona gwiazdką” | [G 308] |
| deklaracja `BLOK` | **zabronione**: `BLOK (4) : * ALA` jest błędne | [G 68] |
| deklaracja `STRUKTURA` | „gwiazdkę przed nazwą bloku opuszczamy, ponieważ rozkaz STRUKTURA dotyczy tylko bloków liczbowych” | [SB 65; W2 111] |

Przypisanie wszystkim elementom bloku: `A(=I,=J) = W` — zdanie przypisujące wielokrotne [G 100–102; JL 77–78]; opis w [05](05-zdania.md) §2.2. Zmienne kontrolujące przebiegają zakresy „zadeklarowane lub obliczone przy pomocy zdań: BLOK, STRUKTURA, TABLICA” [G 100], czyli bieżącą strukturę.

Funkcje związane z blokiem [G 308–309, Dodatek B]:

- `ELM(A)` — ilość *elementów* (nie słów) bloku, tablicy lub struktury; dla zmiennej prostej 1. Przykład: `BLOK (3) : A`, `I = ELM (A)` daje 4 [G 309].
- `ADR(A)` — adres pierwszego miejsca pamięci bloku (suma stałej niezależnej i adresu); nie wolno go dzielić ani mnożyć [G 308–309]. Przykład ten daje test układu pamięci: §6.3.

### 3.10. Błędne `BLOK` (G 68) i błędy translacji

Z [G 68], dosłownie:

```
BLOK (I,6, 0.3) : C   (pierwszy zakres indeksu jest zmienną a nie liczbą całkowitą,
                       trzeci zakres jest ułamkowy)
BLOK (-7) : B         (zakres indeksu jest ujemny)
BLOK (4) : * ALA      (nazwa bloku poprzedzona jest gwiazdką)
A = 7.7               (wcześniej użyto zmiennej A, a
BLOK (3) : A           następnie zadeklarowano ją jako blok)
```

Dodatkowo [G 379–381; SB 96–97]: 21 (za duży blok), 22 (brak miejsca w translatorze na listy identyfikatorów), 27 („Błędny zakres bloku lub tablicy”; SB: „Ujemny lub ułamkowy zakres wymiaru w deklaracji blok”), 78 (powtórna nazwa), 99 („Program wynikowy nie zmieści się w zadanej pamięci operacyjnej”). Zasada powtórnej deklaracji: „Blok o danej nazwie może być zadeklarowany tylko raz” [G 80]. Zmiana wymiarów to zadanie `STRUKTURA` (§5).

Kolejne ważne własności:

- `BLOK` nie nadaje wartości [G 73]; „Dla bloków wartości nadawane są dopiero w trakcie wykonywania programu” [W2 119].
- Ułamkowy blok jednoelementowy `BLOK (0) : A` jest równoważny zwykłej zmiennej `A`; `A (0) = 1.` i `A` to ta sama zmienna [G 67].
- W ZAM-2 dwa rozdziały, które zaczynają się od `BLOK` o tej samej strukturze, zachowują wartości bloków przy przejściu (`IDZ DO ROZDZIALU`) [W2 116–118; C1 50]; w ZAM-41 tak samo, „pisząc odpowiednio deklaracje BLOK w obu rozdziałach” [G 216; JL 75–76]; szczegóły w §6.5.

---

## 4. `TABLICA` i `TABLICA OKTALNA`

### 4.1. `TABLICA` (dziesiętna) — postać

ZAM-41 [G 72] [pewne]:

```
TABLICA (a1, a2,...,an) : b1
    c0 c1 c2 .....
    :
    ck
    *
```

- `a1…an` — lista zakresów indeksów „ma taką samą postać jak w zdaniu BLOK” (stałe wyrażenia całkowite, n+1 wartości każdy indeks);
- `b1` — nazwa tablicy (jedna);
- `c0…ck` — dane: „liczby całkowite lub ułamkowe dziesiętne (w zależności od typu tablicy)”;
- „Ilość danych musi być dokładnie taka jak rozmiar tablicy. Po danych, w oddzielnym wierszu, musi wystąpić gwiazdka.”

Pierwszy wiersz jest częścią deklaracyjną (nazwa, zakresy, rozmiar); „W następnych wierszach stanowiących drugą część zdania zapisuje się wartości początkowe tablicy” [G 72].

ZAM-2 [W2 118–119; gramatyka W2 190 def. 6, 196–197 def. 43–47] [pewne]: `TABLICA (n, m, ..., k) : nazwa`, od następnego wiersza liczby „według zasad przygotowywania danych wejściowych /patrz rozkaz CZYTAJ/”, a po nich wiersz z `*`. Gramatyka: `TABLICA(⟦<całkowita>⟧):<nazwa> (KL) <blok liczbowy> (KL) *`; blok liczbowy to ciąg `<separator wejść>[+|-]<całkowita>` albo `<separator wejść>[+|-]<ułamkowa>`; separator to spacja lub (KL), po którym może stać komentarz wejść zaczynający się literą [W2 196–197].

### 4.2. Typ, dane, komentarze

- **Typ:** tablica całkowita musi być poprzedzona deklaracją `CALKOWITE` [G 72]; nazwa tablicy nie może być nazwą bloku [G 39]. Tablica jest „blokiem, któremu w programie źródłowym przyporządkowano wartości początkowe” [G 39]; opis bloku i zmiennych indeksowanych stosuje się w pełni [G 39].
- **Tablica całkowita** — dane tylko całkowite, ze znakiem lub bez („liczba nie poprzedzona znakiem jest dodatnia”). **Tablica ułamkowa** — dane ułamkowe lub całkowite, przy czym „liczby całkowite będą potraktowane jak ułamkowe zwykłe z kropką po ostatniej cyfrze” [G 73].
- **Separatory:** spacja (w danych „znak istotny”, oddziela dwie kolejne liczby) i NL; w jednym wierszu może być więcej niż jedna liczba [G 73]. Dopuszczalna jest dowolna liczba spacji [wniosek z W2 196 def. 46].
- **Komentarze w danych:** „Komentarz zaczyna się od dowolnej litery, może zawierać dowolny ciąg znaków nie zawierający znaków: =, :, NL. Dowolny z powyższych znaków (=, :, NL) kończy komentarz” [G 73] [pewne]. W W2 gramatyka: komentarz zaczyna się od litery i kończy się `:` lub `-` [W2 197 def. 47]; w C1 (notatki) „kończą na =, :” [C1 notatki]. Odczyt `-` w gramatyce W2 jest prawdopodobnie błędem druku/OCR dla `=` [wniosek; jedno źródło].
- **Koniec tablicy:** wiersz zawierający wyłącznie `*`. Jest obowiązkowy [G 72, 75]. Brak gwiazdki to błąd [G 74]. Translator zgłasza: 3 („W procesie translacji zdania TABLICA natrafiono na informację nie należącą do odpowiedniej klasy danych”), 4 („Liczba … nie jest poprawna (dotyczy to również danych zdania TABLICA)”), 11 („Zdanie rozpoznane jako TABLICA jest niepoprawnie zbudowane”), 28 („Ilość elementów TABLICY nie jest zgodna z ilością zadeklarowaną”), 36 („W tablicy typu całkowitego wystąpiła stała typu ułamkowego”), 77 (nazwa już użyta) [G 378–381].
- **Kolejność:** dane wypełniają tablicę wierszami (§3.6) [G 37; W2 100]. Przykład JL [77]: `TABLICA (2,3) : Z` z wierszami `2 5 6 7 / 3 12 -5 4 / 4 5 6 7` i `*`; `Z (1,0)` ma wartość 3.
- **Miejsce w pamięci:** „dane tablicy pozostają w programie wynikowym” i są automatycznie omijane przy wykonaniu [G 73]; w ZAM-2 tablica leży „w tej części pamięci, w której mieści się program obliczeń” [W2 119]. Kolejne zdania `TABLICA` „nie zajmują spójnego obszaru pamięci. Nie mogą stanowić podpól” [G 73].
- **Wymóg kolejności:** `TABLICA` musi wystąpić w programie wcześniej niż użycie jej elementów [G 72, 74].
- **Wartości można zmieniać** w czasie wykonania [W2 120]. Przy ponownym wejściu do rozdziału (`IDZ DO ROZDZIALU`) następuje „regeneracja”: „W szczególnym przypadku wartości tablicy będą takie jak w programie źródłowym, mimo że np. w poprzednim wykonaniu były zmieniane” [G 215] [pewne].
- **Skala (ZAM-2):** tablica ułamkowa jest wprowadzana w skali ustalonej wcześniejszą deklaracją `SKALA … PARAMETRÓW` [W2 119–120; C1 notatki]; w ZAM-41 nie ma skal (patrz [03](03-liczby-i-arytmetyka.md) §3).

**Różnice `TABLICA` ↔ `BLOK` (ZAM-41)** [G 73] [pewne]:

1. `BLOK` tylko rezerwuje pamięć, `TABLICA` dodatkowo nadaje wartości początkowe.
2. Pole bloku jest rezerwowane „z puli pamięci roboczych”, dane tablicy zostają w programie wynikowym.
3. Kolejne `TABLICA` nie tworzą spójnego obszaru (nie tworzą pola/podpól).

Zalecenie: pisać `TABLICA` bezpośrednio po deklaracjach `BLOK` [G 73].

### 4.3. Przykłady `TABLICA` (G 74–75)

Poprawne [G 74], przepisane jak w druku:

```
TABLICA (0) : ALA
   1.7
   *
TABLICA 1,2 : A
   3.7 + 4.2 -3.2
A (1,0) = 3.5
A (1,1) : 14
A (1,2) = -12

   *
CALKOWITE : B
I = 3
TABLICA (3) : B
   1  TO JEST TABLICA CALKOWITA
   2
   3    4
   *
I = I + B (3)
```

Objaśnienia druku: komentarze `A (1,0) =`, `A (1,1) :` i `A (1,2) =` są pominięte, liczby całkowite są równoważne `14.` i `-12.`, gwiazdka obowiązkowa; po `I = 3` wykona się następne zdanie `I = I + B (3)` — „tablica automatycznie zostanie ominięta” [G 74]. Czyli:

- `ALA` ma 1 element `1.7`;
- `A` (zakresy 1 i 2, tj. 2×3) ma dane: `3.7`, `+4.2` (w druku `+ 4.2`, ze spacją), `-3.2`, `3.5`, `14.`, `-12.`, czyli `A(0,0)=3.7`, `A(0,1)=4.2`, `A(0,2)=-3.2`, `A(1,0)=3.5`, `A(1,1)=14.`, `A(1,2)=-12.`;
- `B` (całkowita, zakres 3, 4 elementy): `1 2 3 4` (komentarz `TO JEST TABLICA CALKOWITA` kończy się na NL); `B(3)=4`, po `I = I + B (3)` zmienna `I` ma wartość 7 (`I` jest tu ułamkowe, bo nie ma jej na liście `CALKOWITE`, więc 7.0).
- Szczegóły druku do uwagi: w drugiej tablicy zakresy podano bez nawiasów (`TABLICA 1,2 : A`), co W2 i gramatyka wykluczają [wniosek: literówka druku, P8]; `+ 4.2` ze spacją między znakiem a cyfrą; w objaśnieniu druku jest `B (3,)`, prawdopodobnie błąd druku.

Błędne [G 74–75]:

```
CALKOWITE : B
TABLICA (1) : B
   1                (liczba ułamkowa w tablicy całkowitej i brak gwiazdki na końcu)
  -2.
C (1,1) = C (1,1) -1 (wcześniej odwołano się do elementu tablicy niż została zadeklarowana)
TABLICA (1,1) : C
   1  2
   3  4
   *
TABLICA (4) : K
   1  2                (brak jednego elementu)
   3  4
   *
```

Tu `TABLICA (4) : K` wymaga 5 danych (`K(0)…K(4)`), dane są 4.

### 4.4. `TABLICA OKTALNA`

ZAM-41 [G 76–78] [pewne]:

```
TABLICA OKTALNA (a1, a2,...,an) : b1
      c0 c1 c2 ...
      :
      ck
      *
```

- Zakresy jak w `BLOK`; dane to „liczby oktalne krótkie lub długie” (krótka: do 8 cyfr, długa: 9–16); „Ilość danych musi być dokładnie taka sama jak rozmiar tablicy”; gwiazdka w osobnym wierszu.
- **Tablica całkowita:** dane tylko krótkie oktalne [G 76]. `66` oktalne to dziesiętnie 54 (`6×8+6`): w przykładzie [G 77] `C (1,2) + 10` jest traktowane jako zmienna całkowita o wartości 54 „niezależnie od tego w jaki sposób nadano jej wartość” (wynik `A` w zdaniu `1) A = C (1,2) + 10` to 64).
- **Tablica ułamkowa:** dane długie lub krótkie; krótka jest przekształcana do długiej: „Liczba oktalna krótka jest równoważna liczbie oktalnej długiej, której pierwsze cyfry są takie jak dana liczba krótka a ostatnie osiem cyfr są zerami” [G 76].
- Separatory (spacja, NL) i komentarze — jak w tablicy dziesiętnej [G 77].
- Błędna [G 78]:

  ```
  CALKOWITE : K
  TABLICA OKTALNA (1) : K
  12345678          (wystąpiła cyfra 8 w K (0) i
  123456700          dziewięć cyfr w K (1))
  ```

  Translator: 9 („Wielkość rozpoznana jako liczba oktalna zawiera więcej niż 16 cyfr lub posiada cyfrę 8 lub 9”) [G 378].
- Przykład poprawny [G 77]:

  ```
  TABLICA OKTALNA (2) : A
  A (0) = 77.77.77.00.12.34.56.70
  A (1) = 77.77.77.00.1
  A (2) =    77.00.77
          *
  ```

  (`A (0) =` itd. to komentarze). `A(1)` ma 9 cyfr (długa) i według druku jest równoważna szesnastocyfrowej `0000000.77.77.77.00.1`; `A(2)` jest krótka (6 cyfr `770077`), jako krótka `00.77.00.77`, jako długa `00.77.00.77.0000.0000`. Druk zapisuje liczbę szesnastocyfrową z 7 zerami wiodącymi (to daje 7+9 = 16 cyfr przy liczeniu cyfr; kropki nie liczą się) [G 77; P9]. Reguły zapisu liczb oktalnych (kropki, pary cyfr, wyrównanie do prawej dla krótkich i całkowitych) są w [03](03-liczby-i-arytmetyka.md) §4.
- `TABLICA OKTALNA (0) : B` z jedną daną `77.77.11` [G 77].

ZAM-2 [W2 120; C1 notatki; gramatyka W2 197 def. 48–50, 198 def. 59–61] [pewne]: elementy to słowa bulowskie krótkie (6 cyfr oktalnych = 18 bitów) albo długie (12 cyfr = 36 bitów); blok jest jednorodny (`<blok oktalny> ::= <blok krótkich> | <blok długich>`), nie mieszany. Kropki w W2 wolno stawiać w dowolnych miejscach (`074.562.321.777`, `7777.0000.7777`, `252525.252525`, `721641002731`; ostatni element `333.333.333.333.` ma kropkę końcową) [W2 120]. Przykłady: `TABLICA OKTALNA (5) : ALFA` (6 słów długich) i `TABLICA OKTALNA (1, 2) : KAPPA` (2×3 słów) [W2 120].

JL pokazuje `TABLICA (1) : ZHP` z szesnastocyfrowymi słowami oktalnymi w jednym wierszu rozdzielonymi spacją i kropką (`3624317777733325  .   4321567035777777`) [JL 77] (JL nazywa to w tekście tablicą oktalną; zapis bez słowa `OKTALNA` jest błędem druku [wniosek, P8]).

---

## 5. `STRUKTURA`

### 5.1. Co to jest

`STRUKTURA` zmienia **w czasie wykonania** ilość i zakresy indeksów bloków (pól) już zarezerwowanych. Nie rezerwuje pamięci, nie zmienia adresu początku. To wykonywalne zdanie (tworzy program wynikowy), w odróżnieniu od `BLOK`, które jest deklaracją statyczną [G 79–80] [pewne]. Zmienia sposób liczenia położenia elementu (wzór (1)) i rozmiar bloku (`ELM`, `CZYTAJ`).

### 5.2. Postać

ZAM-41 [G 79] [pewne]:

```
STRUKTURA a1, a2,...,an : b1, b2,...,bk
```

- `a1…an` — wyrażenia arytmetyczne **całkowite** („wchodzą w skład listy zakresów indeksów”), mogą zawierać zmienne;
- `b1…bk` — nazwy bloków (bez gwiazdki); lista może być przenoszona;
- „Ze względu na postać parametrów, zdania BLOK i STRUKTURA różnią się tylko tym, że zakresy indeksów STRUKTURY mogą być wyrażeniami arytmetycznymi” [G 79].

W G zapis składni brzmi `STRUKTURA a1, a2,...,an : …` bez nawiasów, ale wszystkie przykłady G, SB, JL i W2 mają nawiasy: `STRUKTURA (9,9) : A` [G 81], `STRUKTURA(N):A` [SB 69]. Postać z nawiasami jest właściwa [wniosek].

ZAM-2 [W2 118; gramatyka W2 190] [pewne]: `STRUKTURA (I, J, ..., K) : lista`; `I, J, …, K` to „zmienne lub liczby całkowite” — gramatyka dopuszcza tylko `<nazwa>` lub `<całkowita>` (bez wyrażeń) [W2 190 def. 6]. Przykłady: `STRUKTURA (ALFA) : A, B`, `STRUKTURA (N, 5) : BETA, G3`, `STRUKTURA (K, L, M) : CX2, B, D` [W2 118]. C1/W2 piszą w opisie list `STRUKTURA: (N, M, 6) : A, B, C` [W2 111; C1 46].

### 5.3. Znaczenie liczb po `STRUKTURA`

Parametry mają to samo znaczenie co w `BLOK`: **zakres** (największy indeks), wymiar = zakres+1 [G 80: „Znaczenia pojęć: zakres indeksu pola, wymiar indeksu pola, rozmiar pola … są takie same jak odpowiednio pojęcia dla bloków”] [pewne, ZAM-41]. Przykłady: `STRUKTURA (2,3,1) : A` → rozmiar 3×4×2 = 24 [G 81]; `STRUKTURA (4-1, 6-1) : A` → 4×6 [G 83]; `STRUKTURA(N) : A` czyta N+1 liczb [JL 85; SB 69]; `STRUKTURA(2) : U` — „bloki U i V zawierają po trzy liczby każdy” [SB 65]. W SB (tabela §30) `STRUKTURA(2,3): A,B,C` „rezerwujemy po (2+1)x(3+1) = 12 miejsc” [SB 90]. W ZAM-2 W2 podaje tylko, że chodzi o „wspólne zakresy indeksów” [W2 118]; zgodność z n+1 [wniosek, jedno źródło: analogia do `BLOK`].

### 5.4. Zasięg ważności `STRUKTURA` (statyczny w tekście, dynamiczny w wartościach)

[G 82–83] [pewne]:

1. Od zdania `BLOK`/`TABLICA`/`TABLICA OKTALNA` do najbliższego (w kolejności **napisania**) zdania `STRUKTURA` blokami i zmiennymi indeksowanymi „rządzi deklaracja BLOK”: wymiary są stałymi wyliczonymi w translacji, `STRUKTURA` nie ma wpływu na ten odcinek.
2. Od zdania `STRUKTURA` do następnego `STRUKTURA` (tej samej nazwy) albo do końca programu głównego/podprogramu rządzi ono: „dla poprawnego obliczania względnego położenia zmiennej indeksowanej lub dla obliczania rozmiaru bloku … należy wykonać poprzedzające je zdanie STRUKTURA”.
3. Wartości policzone przez dane zdanie `STRUKTURA` obowiązują w jego odcinku tekstu „tak długo … aż nie zostanie ponownie wykonane to samo zdanie STRUKTURA, niezależnie od wykonywania innych zdań STRUKTURA dotyczących tej samej nazwy”.

Wniosek dla interpretera [wniosek, bezpośrednio z tekstu]: **wymiary są własnością zdania `STRUKTURA` (parą: zdanie × nazwa bloku), a każde odwołanie do zmiennej indeksowanej bierze wymiary od tego zdania `STRUKTURA`, które *tekstowo* je poprzedza** (albo od `BLOK`, jeśli żadne nie poprzedza). Skok wstecz za zdanie `STRUKTURA` nie przełącza wymiarów w odcinku starszego zdania. Przykład z G [83]:

```
BLOK (24-1) : A
A (12) = 12                        (obowiązuje BLOK: 24 elementy, 1 indeks)
1) STRUKTURA (4-1, 6-1) : A
   A (2,1) = 2 ◊ 6+1               (obowiązuje zdanie 1: 4 x 6; A(2,1) to element nr 13)
2) STRUKTURA (3-1,4-1,2-1) : A
   A (1,2,3) = 1 4 + 3/ 2 + 1      (obowiązuje zdanie 2: 3 x 4 x 2)
```

Obliczenia: `A(2,1)` w odcinku 1 to element `2·6+1 = 13`; `A(1,2,3)` w odcinku 2 daje `(1·4+2)·2+3 = 15`, przy czym trzeci indeks 3 przekracza zakres 1 (wymiar 2), czego translator i maszyna nie sprawdzają (§3.8). Prawa strona `1 4 + 3/ 2 + 1` jest w druku niejasna (brak znaku między `1` i `4`, odczyt niepewny; obraz [G 83] pokazuje `1 4 + 3/ 2 + 1`) — nie jest to wzór na pozycję i zachowano ją jak w druku [P10].

### 5.5. Ograniczenia

- Każda nazwa z listy musi występować wcześniej w `BLOK`, `TABLICA`, `TABLICA OKTALNA` albo być blokiem formalnym podprogramu [G 79].
- Nowy rozmiar nie może przekroczyć **pola**. Błędny przykład [G 82]:

  ```
  BLOK (4) : A
  BLOK (5) : B
  STRUKTURA (5) : A     (blok A jest ostatni w polu i obszar objęty przez strukturę przekracza pole)
  ```

  W §6 widać, że `A` jest zadeklarowany pierwszy, więc leży najwyżej w pamięci; pole (A, B) ma 5+6 elementów, a `A` miałby 6. Blok można więc rozszerzyć na cały obszar od jego początku do końca pola. [Wniosek: „obszar objęty” = od adresu bloku do końca pola.] Dla bloku leżącego w środku pola rozszerzenie wchodzi w kolejne (wyżej leżące) bloki; to jest zamierzone, patrz przykład 3 niżej.
- `Z` ułamkowe lub bez wartości jako parametr to błąd [G 82]:

  ```
  BLOK (4) : A
  STRUKTURA (Z) : A     (Z nie posiada wartości oraz jest ułamkowe)
  Z = 3
  ```
- `STRUKTURA` przed `BLOK` to błąd [G 82]:

  ```
  CALKOWITE : I
  I = 7
  STRUKTURA (I) : A     (zdanie STRUKTURA wystąpiło wcześniej niż deklaracja BLOK)
  BLOK (100) : A
  ```
- Brak deklaracji to błąd translacji 33 („Niezadeklarowany BLOK lub STRUKTURA”) [G 380; SB 96].

### 5.6. Przykłady poprawne (G 81) z wynikami

```
1) BLOK (99) : A        (zarezerwuj 2x100 miejsc dla bloku jednowymiarowego)
   A (99) = 199         (wartość ostatniego elementu jest równa 199)
   STRUKTURA (9,9) : A  (pole zarezerwowane dla bloku A niech będzie dwuwymiarowe o wymiarach 10x10)
   Z = A (9,9)          (ostatni element pola A jest równy 199.)
   STRUKTURA (2,3,1) : A (od tej pory pole A będzie trójwymiarowym blokiem o rozmiarze 3x4x2 = 24)
   A (1,1,1) = (1 ◊ 4 + 1) ◊ 2 + 1
```

`A(9,9)` leży na pozycji `9·10+9 = 99`, a więc to ten sam element, co `A(99)` w 1D, `Z` = 199. `A(1,1,1)` leży na pozycji `(1·4+1)·2+1 = 11`; druk pokazuje to wyrażenie jako ilustrację wzoru (1).

```
2) CALKOWITE : I, J
   BLOK (49) : A
   I = 3
   J = 4
   STRUKTURA (I-1,J) : A (wyznacza pole 2x3x5 = 30 miejsc)
   A (I-2,2) = 1.7
```

`STRUKTURA (2,4)` → wymiary 3×5 = 15 elementów po 2 miejsca = 30 miejsc (druk: „2x3x5”). `A(I-2,2)` = `A(1,2)` na pozycji `1·5+2 = 7`.

```
3) BLOK (1,3) : A       (te dwie deklaracje wyznaczają pole B i podpole A)
   BLOK (2,2) : B
   STRUKTURA (3 ◊ 3 + 2 ◊ 4 -1) : B   (wyznacza jednowymiarowe pole (B) o rozmiarze równym
                                       sumie rozmiarów bloków A i B)
   STRUKTURA ((2+1) ◊(2+1)  -1) : B   (zamiana obu bloków dwuwymiarowych na jednowymiarowe)
   STRUKTURA ((1+1) ◊(3+1)  -1) : A
   STRUKTURA (1,1) : A,B              (z obu bloków wybrano pola po 2 x 2 elementy)
```

`A` ma 2×4 = 8 elementów, `B` ma 3×3 = 9, razem 17. `3◊3+2◊4-1 = 16` → zakres 16, 17 elementów, czyli całe pole B+A jako jeden wektor (B jest zadeklarowany drugi, więc leży niżej i pole zaczyna się od `B(0)`). Następnie `B` ma zakres 8 (9 elementów), a `A` zakres 7 (8 elementów) — to zwykłe odtworzenie obu bloków jako wektorów. `STRUKTURA (1,1) : A,B` daje obu po 2×2 elementy.

### 5.7. `STRUKTURA` a `BLOK`: różnice (G 79–80)

| | `BLOK` | `STRUKTURA` |
|---|---|---|
| pamięć | rezerwuje | nie rezerwuje, wymaga wcześniejszej rezerwacji (`BLOK`/`TABLICA`/formalny) |
| kiedy działa | statycznie (translacja), nie tworzy kodu | wykonywalne zdanie; zmienia wymiary w czasie pracy |
| zakresy | stałe wyrażenia (+, −, ◊, liczby) | dowolne wyrażenia całkowite, także ze zmiennymi |
| kolejność nazw na liście | istotna (porządek rezerwacji) | bez znaczenia |
| ile razy dla nazwy | raz | wielokrotnie |
| początek obszaru | — | „zmienna o tej samej nazwie i z wszystkimi indeksami równymi zero zawsze reprezentuje to samo miejsce pamięci niezależnie od tego czy dany blok podlegał strukturowaniu” [G 80] |

Wzór na położenie jest wspólny [G 80]. „Mówiąc o blokach będziemy mieli na myśli zbiór zmiennych wyznaczony zarówno przez deklarację BLOK, zdania TABLICA lub TABLICA OKTALNA jak i … dynamicznie … przy pomocy zdania STRUKTURA” [G 80].

### 5.8. `STRUKTURA` w podprogramie (skrót; szczegóły w 08)

Dla bloku formalnego „zakłada się, że pole pamięci dla bloku zostało zarezerwowane”, a zamiast `BLOK` pojawia się `STRUKTURA` „najlepiej na początku podprogramu”; w wyrażeniach zakresów mogą wystąpić parametry formalne [G 194]. Przykład SB [64–66]: `PODPROGRAM : ILOCZYN(*U, *V)` / `STRUKTURA (2) : U,V`. W SB `STRUKTURA` w podprogramie „pełni tę samą rolę, co rozkaz BLOK w programie głównym”, ale nie rezerwuje pamięci; gdyby podprogram potrzebował nowej, użyłby `BLOK` [SB 65]. W programie głównym `STRUKTURA(N):A` przed `CZYTAJ: *A` wczytuje N+1 liczb [SB 69; JL 85]: „W przypadku nie zadeklarowania struktury N maszyna wczytywałaby zbiór 50-cio liczbowy o nazwie A” [JL 85].

### 5.9. M22

`STRUKTURA A(W:Y:…)` [M22 38–40, tablica rozkazów lp. 15, PDF 54]: wymiary mogą być wyrażeniami (`STRUKTURA U(N+1:N+1)`), parametry to liczby (nie maksymalne indeksy); `A(I:K)` ≡ `A(I·Y+K)`; wymagana we wszystkich podprogramach ze zmiennymi wieloindeksowymi. Zmienne wieloindeksowe są zapisywane z dwukropkiem `A(I:J:K)`.

---

## 6. Rezerwacja i przydział pamięci

### 6.1. Ile miejsc zajmuje co (ZAM-41)

| Obiekt | Miejsc (słów 24-bitowych) | Źródło |
|---|---|---|
| zmienna prosta całkowita | 1 | [G 33, 36; SB 13; JL 78] [pewne] |
| zmienna prosta ułamkowa | 2 kolejne | [G 36; SB 13; JL 78] [pewne] |
| element bloku/tablicy całkowitego | 1 | [G 36, 66] [pewne] |
| element bloku/tablicy ułamkowego | 2 kolejne | [G 36, 66] [pewne] |
| blok całkowity o `k` elementach | `k` | [G 66] [pewne] |
| blok ułamkowy o `k` elementach | `2k` | [G 66] [pewne] |
| liczba dwuprecyzyjna | blok ułamkowy 2-elementowy albo całkowity 4-elementowy (4 słowa) | [G 314–315, Dodatek B] (patrz [03](03-liczby-i-arytmetyka.md) §8) |

Cytat [G 36]: „Każdemu elementowi bloku przydziela się jedno miejsce pamięci gdy blok jest całkowity i dwa kolejne miejsca gdy blok jest ułamkowy. Obszar pamięci przydzielany dla bloku jest zwarty.”

W SB „komórka” to słowo krótkie: liczba ułamkowa mieści się w dwóch kolejnych komórkach, całkowita w jednej (do 7 cyfr) [SB 13, 31]; „w dwóch komórkach pamięci mieści się jedna liczba ułamkowa lub 2 liczby całkowite” [SB 31]. Nie ma wyrównania: element ułamkowy może zaczynać się pod nieparzystym adresem względnym; „ze względu na nieparzystą ilość miejsc zajmowanych przez blok I, zmiennej K (7) odpowiada to samo miejsce pamięci co zmiennej I (2) oraz pierwszej części N (0)” [G 70] [pewne].

### 6.2. Obszar pamięci programu wynikowego

[G 244–245; JL 32, 75]:

- Rys. 2 w G [244] pokazuje pamięć od adresu 0 w górę: sekcja startowa i miejsca robocze → pole rozdziału (kod) → pole wolne → **pole zmiennych** do adresu `n` z zdania `PAO : n`. „n jest adresem pierwszego niedostępnego słowa”; domyślnie program dostaje całą pamięć, jaką ma translator [G 245].
- JL [32, 75]: adresy 0–856 zajmuje system operacyjny, **856–15872 to obszar programisty** (około 15 000 słów), 15872–20480 supervisor; „Program rośnie od 856 w górę, bloki i zmienne od końca obszaru w dół” (rys. [JL 75]: „Kierunek zapisu programu” w dół od 856, „Kierunek zapisu bloków i zmiennych” w górę od 15872) [pewne: zgodne G i JL].
- Wartości `PAO` w przykładach: `12000` [G 245], `11000` [JL 46–50], `PAO = 15872` w wydruku konfiguracji zdania `TYTUL` [G 227].

Dokładne umiejscowienie pierwszego bloku względem `PAO` (czy najwyższy element leży na `n-1`) źródła nie podają, ale z definicji `n` („pierwsze miejsce niedostępne”) wynika, że blok pierwszy kończy się na `n-1` [wniosek].

### 6.3. Algorytm rezerwacji bloków (ZAM-41)

[G 68–70] [pewne]:

> „Miejsce w pamięci operacyjnej rezerwuje się dla bloków w kolejności odwrotnej niż ta, w której wystąpiły ich deklaracje w programie. Jeżeli między kolejnymi zdaniami BLOK nie występują inne zdania (z wyjątkiem deklaracji CALKOWITE) to między obszarami zarezerwowanymi dla kolejnych bloków nie wystąpią żadne luki i będziemy mówili, że taki ciąg deklaracji wyznacza pole pamięci.”

- **Pole** to ciąg kolejnych zdań `BLOK` (przedzielonych co najwyżej `CALKOWITE`); jego nazwą jest nazwa bloku z ostatniej deklaracji; „Podpolami danego pola będziemy nazywać takie pole, które można otrzymać pomijając kolejno od końca deklaracje BLOK” [G 69].
- Zdanie `BLOK` z `m` nazwami = `m` zdań `BLOK` w podanej kolejności [G 68].
- Model [wniosek, spójny z G 69–71, 308 i G 288]: translator utrzymuje stos rosnący **w dół**. Każde zdanie `BLOK` zajmuje następny wolny obszar poniżej poprzednio zajętego; wewnątrz bloku elementy rosną w górę (wiersze, wzór (1)). Dlatego pierwszy zadeklarowany blok ma najwyższe adresy, a ostatnio zadeklarowany najniższe i to on „otwiera” pole.

**Przykład G [69–71, rys. 6]** — deklaracje:

```
CALKOWITE : I,J
BLOK (2)  : M,N,I
BLOK (3)  : J,K
BLOK (1,2) : L
```

Kolejność w pamięci od najniższego adresu: `L, K, J, I, N, M`. Obliczone położenie (słowa liczone od `L(0,0)` = 0; `I`, `J` całkowite, pozostałe ułamkowe):

| Blok | Elementy | Miejsc | Adresy względne | Rys. 6 |
|---|---|---|---|---|
| `L (1,2)` | 2×3 = 6 ułamkowych | 12 | 0–11 | „12 miejsc pamięci (6 elementów długich)” |
| `K (3)` | 4 ułamkowe | 8 | 12–19 | „8 miejsc” |
| `J (3)` | 4 całkowite | 4 | 20–23 | „4 miejsca” |
| `I (2)` | 3 całkowite | 3 | 24–26 | „3 miejsca” |
| `N (2)` | 3 ułamkowe | 6 | 27–32 | „6 miejsc” |
| `M (2)` | 3 ułamkowe | 6 | 33–38 | „6 miejsc” |
| razem | | 39 | 0–38 | |

Pierwszą zmienną całego pola jest `L(0,0)`, ostatnią `M(2)` [G 70]. Wnioski G [70] sprawdzone obliczeniem: `L(2,2)` (pozycja 8, adres 16) = `K(2)`; `L(1,3)` (pozycja 6, adres 12) = `K(0)`; `K(4)` (adres 20–21) pokrywa `J(0)` i `J(1)`; `K(7)` (adres 26–27) to `I(2)` i pierwsza połowa `N(0)` (adres 27). Wszystkie zgodne z tekstem.

**Niezależne potwierdzenie z funkcji `ADR`** [G 308]:

```
CALKOWITE: I,B,A
BLOK(7) : A,B,C
()= F (ADR (A))
()= F (ADR (B) + 8)       (to zdanie jest równoważne zdaniu powyższemu)
()= F ( ADR (C) + 8)      (blok zaczynający się w pamięci operacyjnej od miejsca C (4))
```

`A` i `B` są całkowite (8 słów każdy), `C` ułamkowy (16 słów); w kolejności odwrotnej jest `C` (adres 0), `B` (16), `A` (24); `ADR(B)+8 = ADR(A)` i `ADR(C)+8` to `C(4)` — zgodne z modelem; przy kolejności zgodnej z deklaracją `ADR(B)+8` wskazywałoby `C`.

### 6.4. Zmienne proste

- Pierwsze wystąpienie zmiennej prostej w programie powoduje przydzielenie jej miejsca (1 lub 2 słowa) [G 67] [pewne]. Gdzie dokładnie, G nie mówi.
- Jedyna wskazówka: wydruk POST MORTEM w G [288]:

  ```
  W  766   0 0 0 0 0 7 3 0
  M  7036  12 2 1 1 5 1 2 1
  IL 7035  3  KH 7034   3   NR 7033        185
  WY 7031  1  Z  7030  64   S  7029    1590093
  J  7027  1  PTW 7025+8.926  PCH 7023  +6.409E+1
  ```

  Adresy zmiennych prostych malejące: `IL 7035`, `KH 7034`, `NR 7033`, `WY 7031`, `Z 7030`, `S 7029`, `J 7027` (całkowite po 1 słowie), potem ułamkowe `PTW 7025` (7025–7026) i `PCH 7023` (7023–7024), tuż pod blokiem `M` (adres 7036). [Wniosek, słaby]: zmienne proste dostają miejsca z tego samego stosu malejącego, w kolejności pierwszego wystąpienia w tekście, po 1 lub 2 słowa; adresy 7032 i 7028 nie występują na liście (mogły należeć do zmiennych nie wypisanych); `W` (adres 766) jest daleko poniżej reszty i źródło tego nie objaśnia (np. tablica w polu programu) [P5].
- **Przenoszenie zmiennych prostych między rozdziałami** SB rozwiązuje deklaracją `BLOK (0)`: „na początku obu tych rozdziałów piszemy rozkaz BLOK, rezerwujący tę samą liczbę komórek pamięci … `BLOK (0) : A,B,C`” [SB 82] — czyli bez nich adres zmiennej prostej nie jest gwarantowany (jedno źródło).

### 6.5. Rozdziały i trwałość zawartości

- „W każdym rozdziale translator rezerwuje miejsca dla bloków programu głównego według tego samego algorytmu i poczynając od tego samego miejsca pamięci operacyjnej. Podczas sprowadzania nowego rozdziału do pamięci, na miejsce poprzedniego, zawartość pamięci operacyjnej, poza potrzebną na rozdział, nie jest zmieniana. Stąd pisząc odpowiednio deklaracje BLOK w obu rozdziałach osiągamy efekt, że w nowouprowadzonym do pamięci rozdziale odpowiednie bloki posiadają już wartość” [G 216] [pewne].
- JL [76]: „Przeniesienie do następnego rozdziału wartości zmiennych i bloków dokonuje się za pomocą użycia w nim identycznych deklaracji i w identycznym porządku”; zmieniają się tylko nazwy, nie adresy (`BLOK (50) : A` / `BLOK (9) : B` w rozdz. 12; `Z1`, `W2` o tych samych wymiarach w rozdz. 14) [JL 75]. Rozdział 17 dołożył `BLOK (20) : H` — dostaje obszar poniżej, `A, B, Z` zostają na miejscach [JL 75].
- W2/C1: dwa rozdziały zaczynające się od `BLOK (99) : B, C` i `BLOK (99) : D, E` — wartości `B, C` stają się początkowymi `D, E` [W2 116–118; C1 50].
- Wejście do rozdziału ponownie „powoduje jego regenerację”; dotyczy wartości tablic [G 215]. Zmienne formalne podprogramu też nie mają wtedy wartości [G 215].

### 6.6. Limity pamięci

Dla ZAM-41 [pewne, o ile podano]:

- Translator potrzebuje około 7 tys. słów pamięci operacyjnej (łącznie z SO-141 co najmniej 12K), co najmniej 8K słów bębna [G 224].
- Obszar programisty ok. 15 000 słów (856–15872) [JL 32, 75] ; obszar zależy od zdania czołówki `PAO` [G 245].
- Program (kod + zmienne) musi się zmieścić: błąd translacji 99 „Program wynikowy nie zmieści się w zadanej pamięci operacyjnej” [G 381; SB 97]; błąd wykonania `PA` „Program nie rozpoczął się wykonywać ze względu na zbyt małą pojemność pamięci operacyjnej” [G 389]; dla rozdziału: „Brak pamięci dla rozdziału, zbyt duży rozdział” [SB 98].
- Rozmiar bloków i tablic jest ograniczony błędem 21 [G 379]; liczba zmiennych całkowitych błędem 71 [G 380].
- Zdania czołówki `PAO`, `BEBEN`, `WYMAGANY BEBEN`, `MINIMALIZUJ`: tylko odsyłacz do 10-system-translator.md i 09-beben-tasmy.md. `MINIMALIZUJ` i `WYMAGANY BEBEN` dotyczą bębna przy włączaniu programu do biblioteki systemu, nie pamięci operacyjnej [G 256].
- Zdanie `PISZ NA BEBEN`: zmienna całkowita zajmuje 1 miejsce bębna, ułamkowa 2, blok tyle, ile w pamięci operacyjnej [G 153]; w ZAM-2 każda informacja zajmowała jedno miejsce (słowo długie), a przy liczbach całkowitych „z każdego miejsca pamięci bębnowej wypisane zostają dwie liczby całkowite” [G 327; W2 214]. Wzór przeliczenia adresu `I` → `I+I` (ułamkowe) wg Dodatku C [G 327].

---

## 7. ZAM-2: `BLOK`, `TABLICA`, `STRUKTURA`, `CALKOWITE`, skale

Dialekt ZAM-2/XYZ [W2 99–102, 116–122, 190, 196–198; C1 33–34, 49–51 oraz notatki `cz1_b.md` dla druku 48–52].

**Pamięć [pewne].** Podstawowa komórka pamięci to słowo długie (36 bitów); jego połówka to słowo krótkie (18 bitów) [C1 15; W2 (rozdz. 1)]. Liczba ułamkowa zajmuje całą komórkę; całkowita „pół komórki pamięci”, w jednej komórce mieszczą się dwie liczby całkowite [C1 18, 21]. Maksymalna liczba całkowita to 131 071 (2^17 − 1) [C1 21; W2 98]. Bęben: słowo długie [W2 214, G 327].

**Co W2 mówi o rezerwacji [jedno źródło + wniosek].** Deklaracja `BLOK` „powoduje zarezerwowanie w pamięci wewnętrznej maszyny odpowiedniej ilości miejsc na pomieszczenie elementów” [W2 116]; przykład `BLOK (99) : B, C` — „rezerwuje 100 + 100 = 200 miejsc” [W2 117]. Czy blok całkowity zajmuje `k` półsłów (`k/2` komórek) czy `k` komórek, tekst nie rozstrzyga (słowo „miejsca” bez rozróżnienia typów) [niewiadoma, P6]. Rozsądna interpretacja z C1 21 („w jednej komórce pamięci możemy zapisać równocześnie dwie liczby całkowite”): blok całkowity ZAM-2 o `k` elementach zajmuje `k` półsłów [wniosek].

**Deklaracje (ZAM-2):**

| Deklaracja | Postać | Zakresy/dane | Źródło |
|---|---|---|---|
| `BLOK` | `BLOK (n, m, ..., k) : lista` | stałe `<całkowita>` 1–5 cyfr (0–99999), n+1 wartości każdy | [W2 116, 198] |
| `STRUKTURA` | `STRUKTURA (I, J, ..., K) : lista` | zmienne lub liczby całkowite (bez wyrażeń), liczba elementów ≤ liczba miejsc `BLOK` | [W2 118, 190] |
| `TABLICA` | `TABLICA (n, m, ..., k) : nazwa` + dane + `*` | dane jak `CZYTAJ`; liczby ułamkowe w skali wg `SKALA … PARAMETRÓW` | [W2 118–120, 197] |
| `TABLICA OKTALNA` | j.w. | słowa bulowskie krótkie albo długie, jednorodne | [W2 120, 197] |
| `CAŁKOWITE` | `CAŁKOWITE : lista` | traci ważność przy zmianie rozdziału/podprogramu | [W2 121] |
| `SKALA DZIESIĘTNA PARAMETRÓW` | `… : n`, `n` ∈ [0,10] | skala wprowadzanych z programem liczb ułamkowych (parametrów) | [W2 121–122] |
| `SKALA BINARNA PARAMETRÓW` | `… : n`, `n` ∈ [0,35] | j.w. (binarnie; `33` w przykładzie W2 122) | [W2 122] |

Skale i ich wpływ na liczby: w [03](03-liczby-i-arytmetyka.md) §3.2. Wymóg: „W każdym programie pojawienie się liczb ułamkowych musi być poprzedzone deklaracją dotyczącą skali parametrów” [W2 122]; parametry występują „w wyrażeniach arytmetycznych, w tablicach, w formułach arytmetycznych i operacyjnych, w rozkazach POWTÓRZ” [W2 122].

**Co jest wspólne z ZAM-41 [pewne]:** domyślny typ ułamkowy, `CAŁKOWITE` jako jedyny sposób deklarowania typu, blok jednorodny, indeksy od zera, układ wierszami i wzór (1), `STRUKTURA` bez rezerwacji, zachowanie wartości bloków między rozdziałami przy identycznych deklaracjach `BLOK`.

**Co różni [pewne]:** zakresy tylko stałe liczbowe; `STRUKTURA` bez wyrażeń; skale parametrów; połówki dla całkowitych; wartości bulowskie 18/36 bitów; kod `Ferranti`.

**Kolejność rezerwacji w ZAM-2.** W2 nie opisuje kolejności rezerwacji dla list nazw ani pól/podpól; podaje tylko, że „deklaracje BLOK rezerwują miejsca pamięci na dane zawsze w ten sam sposób” [W2 116–117] [niewiadoma, P5]. Możliwe, że algorytm odwrotny z G jest ZAM-41-owym uściśleniem.

---

## 8. Różnice ZAM-2 ↔ ZAM-41 i M22

### 8.1. G, Dodatek C (PDF 325–327) — punkty dotyczące deklaracji

Dosłownie [G 326–327] [pewne]:

- (g) „Wprowadzenie działań zmiennoprzecinkowych spowodowało, że funkcja SKL (.) nie ma sensu i wystąpienie jej w programie jest błędem. Również z powyższych przyczyn zdania: `SKALA DZIESIETNA PARAMETROW`, `SKALA BINARNA PARAMETROW`, `USTAW SKALE DZIESIETNIE`, `USTAW SKALE BINARNIE`, `ZWIEKSZ SKALE DZIESIETNIE 0`, `ZWIEKSZ SKALE BINARNIE 0` straciły sens. Jednakże dla ułatwienia prac adaptacyjnych nowy translator je rozpoznaje jako zdanie poprawne i pomija — traktuje jak komentarz.”
- (h) „Zdanie KONIEC ROZDZIALU jest w nowym systemie zbędne i jest przez translator pomijane.”
- (i) nowe funkcje języka kolidują z nazwami starych podprogramów i funkcji definiowanych (§1.4).
- (j) bęben: w ZAM-2 jedno słowo długie na informację; w ZAM-41 słowo krótkie; adres bębnowy `I` w `CZYTAJ Z BEBNA OD I` / `PISZ NA BEBEN OD I` dla danych ułamkowych trzeba podwoić (`I+I`, `2◊I`).
- (e) program ZAM-41 musi być poprzedzony czołówką; „nie mogą występować żadne informacje między rozdziałami”.
- (c) różnice długości słów zmieniają interpretację operacji logicznych.

Dodatek C **nie mówi nic o `BLOK`, `TABLICA`, `STRUKTURA`, `CALKOWITE`** poza powyższym; autorzy twierdzą, że „większość programów napisanych w języku SAKO dla maszyny ZAM-2 daje się przystosować do pracy na maszynie ZAM-41, bez potrzeby analizy treści programu” [G 327].

### 8.2. Zestawienie (ZAM-41 / ZAM-2)

| Cecha | ZAM-41 | ZAM-2 |
|---|---|---|
| nazwa | litera + litery/cyfry, spacje nieistotne | to samo [W2 101] |
| znaczące znaki | zmienne/bloki 4, funkcje/podprogramy 3 [G 32] | zmienne/bloki 4, funkcje/podprogramy 3 [W2 101, 105, 115] |
| typ domyślny | ułamkowy | ułamkowy |
| `BLOK (n)` elementów | n+1 | n+1 (wnioskowane z przykładów; terminologia „zakres” inna) |
| zakresy w `BLOK` | stałe wyrażenia całkowite (+, −, ◊, nawiasy) | liczby naturalne ≤ 5 cyfr |
| zakresy w `STRUKTURA` | dowolne wyrażenia całkowite | zmienne lub liczby |
| kolejność rezerwacji | odwrotna do deklaracji, pola/podpola | nie podana |
| element całkowity | 1 słowo (24 b) | 1/2 komórki (18 b) |
| element ułamkowy | 2 słowa, zmiennoprzecinkowy | 1 komórka (36 b), stałoprzecinkowy ze skalą |
| `TABLICA` ułamkowa | liczby dziesiętne, bez skali | liczby w skali z `SKALA … PARAMETRÓW` |
| `TABLICA OKTALNA` | krótkie (≤8 cyfr) i długie (9–16), mieszanie dozwolone w ułamkowej | krótkie (6 cyfr) albo długie (12 cyfr), jednorodna |
| kontrola indeksów | brak [G 70] | brak wzmianki |
| `SKALA …` | rozpoznawana i pomijana [G 326–327] | wymagana przed liczbami ułamkowymi [W2 122] |
| `KONIEC ROZDZIALU` | pomijany [G 327] | w gramatyce opcjonalny przed `ROZDZIAŁ` [W2 190], opisany jako deklaracja [W2 124] |

### 8.3. M22 (krótko)

[M22 6–15, 28–40, 46–47; tablica rozkazów lp. 12, 15 PDF 52–54] [jedno źródło]:

- **Brak `BLOK`, `CALKOWITE`, `TABLICA`.** Typ zmiennej zależy od **pierwszej litery nazwy**: całkowite `G H I J K L M N O P R`, rzeczywiste `A B C D E S T U V W X Y Z` [M22 46] (w PDF 14 lista z dwoma `M` i `Q`, pominięta `H`, a lista kontrolna PDF 46 jest wiążąca). Zmienne indeksowane: też wg pierwszej litery [M22 31].
- **Bloki deklaruje się w nagłówku programu** liczbą komórek: `F14:A(20)` → `A(0)…A(19)`, „W przypadku bloków zmiennych konieczna jest deklaracja wielkości tych bloków” [M22 31]. `F13:C(30)`, `F16:U(3):V(3):W(3):Z(3)`, `F18:A 12`.
- `STRUKTURA A(W:Y)` — wymiary jako liczby komórek (nie maks. indeks); wyrażenia dozwolone [M22 39].
- Dane do bloków: `WARTOSC A=2,0:-1,0:3,87:5,21` (przy translacji) [M22 32, 75].
- Opis w M22 `F17A:U(9)` wymienia „A(0)…A(9)”, tj. 10 elementów, choć rezerwuje 9 — niespójność tekstu M22 [M22 39] (P11).
- Indeks „może przyjmować tylko wartości całkowite i dodatnie[?]” [M22 31].

---

## 9. Przypadki testowe

Wartości liczone na podstawie wzorów; oznaczenie [G …] wskazuje źródło danych wejściowych, a nie wyniku. Adresy względne to słowa od początku pola.

### 9.1. Rozmiary i położenie

| # | Deklaracja | Wynik | Źródło |
|---|---|---|---|
| 1 | `BLOK (5) : A` | 6 elementów `A(0)…A(5)`; blok ułamkowy zajmuje 12 słów, całkowity 6 | [JL 74; G 66] |
| 2 | `BLOK (7+2,2) : K`, `CALKOWITE : I,J` przed nim | wymiary 10×3, 30 elementów; `K` ułamkowy: 60 miejsc; `K(9,2)` na pozycji 29 | [G 67] |
| 3 | `BLOK (2,4) : B` | wymiary 3×5 = 15; `B(1,0)` pozycja 5; `B(2,4)` pozycja 14; po `B(0,4)` leży `B(1,0)` | [G 36–37] |
| 4 | blok o zakresach 1,2,3 | wymiary 2×3×4 = 24; `C(0,0,3)` poz. 3 → następny `C(0,1,0)` poz. 4; `C(0,2,3)` poz. 11 → `C(1,0,0)` poz. 12; `C(1,2,3)` poz. 23 | [G 37] |
| 5 | blok o wymiarach 3,2,4,5 | element `(1,1,2,4)`: `((1·2+1)·4+2)·5+4 = 74`; (druk ma `(1,2,2,4)`: 94) | [W2 100] |
| 6 | `BLOK (0) : A,B,C` z `CALKOWITE: B` | `A`, `C` ułamkowe (2 słowa), `B` całkowita (1); `A(0)` ≡ `A` | [G 67] |
| 7 | `BLOK (3) : A`, `I = ELM (A)` | `I = 4` | [G 309] |
| 8 | `BLOK (24-1) : A` | 24 elementy, zakres 23 | [G 83] |

### 9.2. Pole i aliasy (rys. 6, G 69–71)

Deklaracje z §6.3. Oczekiwane (dosłownie z G [70] i obliczone):

```
J (0) = 5
J (1) = 2
K (4) = 12.1        (K(4) zajmuje te same dwa słowa co J(0) i J(1): niszczy je)
```

oraz, po `K (2) = 7.5`: odczyt `L (2,2)` daje 7.5; po `K (0) = 1.5`: `L (1,3)` daje 1.5; po `I (2) = 9`: słowo 26 (pierwsze słowo `K(7)`) ma wartość 9, a drugie słowo `K(7)` (27) to pierwsze słowo `N(0)`. Początek `L(0,0)` jest na adresie 0, koniec `M(2)` na 38.

### 9.3. `ADR` (G 308)

Wejście z §6.3. Oczekiwane: `ADR(B)+8 = ADR(A)` (bloki `A`, `B` całkowite o 8 słowach, `A` zadeklarowany wcześniej, więc wyżej); `ADR(C)+8` to adres `C(4)` (blok `C` ułamkowy, 2 słowa na element).

### 9.4. Indeksowanie

| Zapis | Ocena | Źródło |
|---|---|---|
| `C` (blok 3-indeksowy, nie formalny) | poprawny, ≡ `C(0,0,0)` | [G 38] |
| `A (ALA)` (`ALA` całkowita) | poprawny | [G 38] |
| `RAK(I,J+7)` (`I`, `J` całkowite) | poprawny | [G 38] |
| `A(1.3)` | błąd: indeks ułamkowy | [G 38] |
| `A(1-7)` | błąd: indeks ujemny | [G 38] |
| `A(I)` z `I` poza zakresem | nie jest sprawdzane; element z pamięci obok | [G 70] |

### 9.5. `TABLICA`

1. `TABLICA (0) : ALA / 1.7 / *` → `ALA(0) = 1.7` [G 74].
2. `CALKOWITE : B / I = 3 / TABLICA (3) : B / 1 TO JEST TABLICA CALKOWITA / 2 / 3 4 / * / I = I + B (3)` → `B = (1,2,3,4)`; po zdaniu `I = 3` wykona się następne `I = I + B(3)` (tablica omijana) i `I = 7` [G 74].
3. Tablica ułamkowa `A` (zakresy 1,2): `A(0,0..2)=3.7,4.2,-3.2`; `A(1,0..2)=3.5,14.0,-12.0` [G 74].
4. `TABLICA OKTALNA (1,2) : C` całkowita z danymi `1 2 3 / 4 5 66 / *`: `C(1,2) = 54`; `A = C(1,2) + 10` → `A = 64.` [G 77].
5. `TABLICA OKTALNA (2) : A` ułamkowa: `A(2)` z danych `77.00.77` równa się długiej `00.77.00.77.0000.0000`; `A(1)` z `77.77.77.00.1` równa się 16-cyfrowej z zerami wiodącymi [G 77].
6. Błędne: tablica całkowita z `-2.` i brakiem `*`; `TABLICA (4) : K` z 4 danymi; tablica oktalna całkowita z `12345678` (cyfra 8) i `123456700` (9 cyfr) [G 74–78].

### 9.6. `STRUKTURA`

1. `BLOK (99) : A` (ułamkowy, 200 słów), `A (99) = 199`, `STRUKTURA (9,9) : A`, `Z = A (9,9)` → `Z = 199`; po `STRUKTURA (2,3,1) : A` blok ma 3×4×2 = 24 elementy, `A(1,1,1)` na pozycji 11 [G 81].
2. `CALKOWITE : I,J / BLOK (49) : A / I = 3 / J = 4 / STRUKTURA (I-1,J) : A / A (I-2,2) = 1.7` → wymiary 3×5, `A(1,2)` na pozycji 7 (adres `7·2 = 14` słów od początku) [G 81].
3. Pole `B`+`A` z §5.6: `STRUKTURA (3◊3+2◊4-1) : B` → wektor o 17 elementach: `B(0…8)` pokrywa `B`, `B(9…16)` pokrywa `A` [G 81].
4. Zasięg: `BLOK (24-1) : A` / `A (12) = 12` (wymiary z `BLOK`) / `1) STRUKTURA (4-1,6-1) : A` / `A (2,1) = 2◊6+1` (wymiary 4×6; `A(2,1)` = element 13, nadana wartość 13) / `2) STRUKTURA (3-1,4-1,2-1) : A` / `A (1,2,3) = …` (wymiary 3×4×2, `A(1,2,3)` = element 15) [G 83].
5. SB §21: `CALKOWITE:N,I / CZYTAJ:N / BLOK(99):A / STRUKTURA(N):A / CZYTAJ: *A / S=0 / *) S=S+A(I)*2 / POWTORZ:I=0(1)N …` z danymi `N=2`, `A= 1.2  3.4  5.6`, `*` → `S = 1,44+11,56+31,36 = 44,36` [SB 68–69]. Format wydruku `DRUKUJ(3.3,6)` według [07](07-wejscie-wyjscie.md) §2. Tu `CZYTAJ: *A` czyta 3 liczby (N+1), nie 100.
6. Błędne: `STRUKTURA (Z) : A` z ułamkowym `Z`; `STRUKTURA (5) : A` przekraczające pole; `STRUKTURA` przed `BLOK` [G 82].

### 9.7. `CALKOWITE`

- `CALKOWITE : I,I2, * A, F ( ), MAT` — `I`, `I2`, `MAT` całkowite zmienne proste, `A` blok, `F` funkcja [G 64].
- Lista przenoszona `A1,A2,A3, - / B1,K,L, - / Z` [G 65].
- Błędne: `CALKOWITE : A (7)` [G 65].
- Kolejność: `Z = 5` przed `CALKOWITE : Z,M`, potem `M = Z + 2`: nie ma konwersji; `Z` w wyrażeniu to inna, całkowita zmienna bez wartości [G 65].

### 9.8. Wczytywanie bloków z przykładów SB (dane do testów układu)

- `BLOK (9) : A` + `CZYTAJ : *A`, dane `1. -2. 5. 100. 200. 55.5 0. 0.1 0.02 7. *` → suma elementów 366,62 [SB 51–55; obliczone].
- `BLOK (2,3) : A` + `CZYTAJ : *A`, dane `-2. 3.5 20. 131.1 -0.051 10.2 8.777 1. 155. 5600. -99.9 -40.44 *` → wiersz 0: `-2, 3.5, 20, 131.1`, wiersz 1: `-0.051, 10.2, 8.777, 1`, wiersz 2: `155, 5600, -99.9, -40.44`; suma elementów 5787,186 [SB 56–58; obliczone]. (W SB 59 w kolejnym przykładzie występuje `56000.` zamiast `5600.`.)

### 9.9. Błędy translacji i wykonania związane z deklaracjami

Translacja [G 378–382; SB 96–97]: 3, 4, 9, 11, 21, 22, 24, 27, 28, 30, 33, 36, 37, 71, 77, 78, 98, 99. Wykonanie [G 387–389]: `IL` (liczba danych w `CZYTAJ` ≠ liczba elementów bloku; program liczy dalej), `BC`, `BK`, `PA`. **Nie ma** błędu przekroczenia indeksu.

---

## 10. Wskazówki dla implementacji

### 10.1. Model pamięci

1. **Pamięć jako tablica słów 24-bitowych** (ZAM-41), adres = indeks słowa. Zmienna całkowita = 1 słowo, ułamkowa = 2 kolejne słowa (reprezentacja w [03](03-liczby-i-arytmetyka.md)). Tylko tak odtworzy się bit w bit: aliasowanie całkowitych i ułamkowych (przykład `K(4)` niszczący `J(0)`, `J(1)`), `L(2,2)` ≡ `K(2)`, `K(7)` ↔ `I(2)` + połowa `N(0)`, oraz wartości `ADR`. Interpreter, który trzyma osobny wektor na blok i sprawdza zakresy, odwzoruje poprawne programy, ale nie te przykłady z G [70] [wniosek].
2. **Brak kontroli zakresu** jest zachowaniem opisanym [G 70]. Wersja „bezpieczna” (błąd przy wyjściu poza pole) to świadome rozszerzenie. Zalecane: tryb zgodności z modyfikatorem, pozwalający na wyłączenie kontroli, i komunikat wzorowany na stylu Dodatku H, jeśli ma być kontrola.
3. **Zmienne proste:** przydział przy pierwszym wystąpieniu w tekście [G 67]. Kolejność i adresy względem bloków nie są dookreślone, wniosek ze stosu malejącego z G [288] jest słaby (§6.4). Do wyświetlenia POST MORTEM (jeśli będzie) potrzebne są adresy; do reszty semantyki nie.
4. **Pamięć niezainicjowana:** „wartości przypadkowe” [G 58]. Można wypełnić zerami (reprezentacja zera i normalizacja: [03](03-liczby-i-arytmetyka.md)). Błędy `PC`, `AL`, `AX`, `CA` itd. z Dodatku H sygnalizują nieznormalizowany lub nie-ułamkowy argument, więc na prawdziwej maszynie niezainicjowana zmienna ułamkowa często kończyła się takim błędem; interpreter nie musi tego naśladować. Program, który zakłada zerowanie pamięci, jest niepoprawny według G.

### 10.2. Adresowanie elementów (wniosek z wzorów)

```
dim_j = zakres_j + 1                  (dla BLOK, TABLICA, STRUKTURA)
poz(I1..Im) = (...((I1*d2 + I2)*d3 + I3)... )*dm + Im      (m ≤ n liczba podanych indeksów, d_j = dim_j)
adres_słowa = adres_początku(nazwa) + poz * (1 jeśli całkowita, 2 jeśli ułamkowa)
```

- `adres_początku(nazwa)` ustala translator: stos malejący, każdy blok osobno, pierwszy zadeklarowany najwyżej (§6.3).
- `STRUKTURA` zmienia tylko `dim_j` dla pary (zdanie `STRUKTURA`, nazwa); odwołania w odcinku tekstu zdania biorą wymiary z jego ostatniego wykonania (§5.4). Implementacja: tablica „kontekstów strukturalnych” przypisana do tekstowych odcinków; domyślnie kontekst `BLOK` ze stałymi z deklaracji.
- Typ elementu (1 lub 2 słowa) pochodzi z deklaracji `CALKOWITE` w odcinku poprzedzającym `BLOK`/`TABLICA`.
- Zapis pojedynczego bloku wielowymiarowego: pozycja liniowa wystarcza dla `CZYTAJ`, `PISZ NA BEBEN`, `ELM` (liczba elementów = ∏ dim_j bieżącej struktury), `A(=I,=J)` (zakresy bieżące).
- Mniej indeksów niż wymiarów: licząc według wzoru z `m` indeksami (§3.7) [wniosek].
- Indeks nie jest sprawdzany; wynik ujemny to adres poniżej bloku, co w modelu słów jest po prostu mniejszym adresem. Warto zdecydować, że adres poza `[0, PAO)` zgłasza błąd interpretera (odpowiednik „nielegalnego rozkazu”) [wniosek].

### 10.3. Deklaracje w translacji

- Dwa przebiegi lub tablica symboli: deklaracje `CALKOWITE`, `BLOK`, `TABLICA` działają **w kolejności tekstu**; deklaracja musi poprzedzać użycie (`Z = 5` przed `CALKOWITE : Z` tworzy dwie różne zmienne).
- Błędy do wykrycia w translacji: powtórna nazwa bloku (78), tablica o nazwie już użytej (77), zakres zmienna/ułamkowy/ujemny (27), indeks ułamkowy (30), liczba indeksów większa niż zadeklarowana (24), brak deklaracji (33, 98), niezgodna liczba danych `TABLICA` (28), liczba ułamkowa w tablicy całkowitej (36), `STRUKTURA` przed `BLOK` (33), element bloku formalnego bez indeksów (37).
- Rozmiary: `TABLICA` wymaga dokładnie `∏(zakres+1)` danych i wiersza `*`.
- Dane `TABLICA` pozostają w programie wynikowym i są inicjowane **przy każdym wejściu do rozdziału** (regeneracja) [G 215].
- Przydział w rozdziałach: każdy rozdział przydziela bloki od tego samego miejsca tym samym algorytmem, a zawartość pamięci między rozdziałami nie jest zerowana [G 216]. W interpreterze wystarczy jedna płaska tablica słów, z `STRUKTURA`-kontekstami i adresami resetowanymi na wejściu do rozdziału.
- Gdy interpreter obsługuje tylko ZAM-41: skale i `KONIEC ROZDZIALU` pomijać jak komentarze [G 326–327].

### 10.4. Co jest niedookreślone

Patrz §11: dokładne adresy zmiennych prostych, limity rozmiarów, zachowanie przy ujemnych stałych wyrażeniach, kontrola zakresu w ZAM-2, układ całkowitych w ZAM-2.

---

## 11. Pytania otwarte

| # | Pytanie | Co wiemy | Źródła |
|---|---|---|---|
| P1 | Czy `STRUKTURA` z mniejszą liczbą indeksów niż wymiarów liczy pozycję dla `m` wskaźników (bez dopełniania)? | Jedno zdanie G: „opuszczenie indeksu … nie jest równoważne zerowej wartości” — brak przykładu | [G 38] |
| P2 | Jaka jest wartość nowego bloku/zmiennej przed zapisem? | „wartości przypadkowe”; błąd `PC`/`AL` wynikają z nieznormalizowanych słów | [G 58; 387–389] |
| P3 | Czy translator wykrywa stałe indeksy poza zakresem lub ujemne (`A(1-7)`)? | G nazywa `A(1-7)` błędnym, ale w liście błędów translacji brak oddzielnego kodu | [G 38; 378–382] |
| P4 | Kontrola zakresu indeksów w ZAM-2 | W2 milczy; przy kodzie XYZ prawdopodobnie brak | [W2 116–118] |
| P5 | Kolejność i adresy zmiennych prostych oraz kolejność rezerwacji w ZAM-2 | zmienne proste: pierwsze wystąpienie; POST MORTEM: adresy malejące; luki 7032 i 7028 niejasne; `W` na 766 | [G 67; 288] |
| P6 | Ile pamięci zajmuje blok całkowity w ZAM-2 (półsłowa czy komórki)? | `BLOK (99) : B, C` → „200 miejsc”; typ elementu 18 bitów | [W2 117; C1 18, 21] |
| P7 | Limity: wielkość bloku (błąd 21), liczba zmiennych całkowitych (71), listy identyfikatorów (22) | wartości nie podano | [G 379–380; SB 96] |
| P8 | Błędy druku: `TABLICA 1,2 : A` bez nawiasów; `TABLICA (1) : ZHP` zamiast `TABLICA OKTALNA`; `I = I + B (3,)` | zapisy niezgodne z gramatyką; przepisano jak w druku | [G 74; JL 77] |
| P9 | `A (1) = 77.77.77.00.1` jako „szesnastocyfrowa `0000000.77.77.77.00.1`” | sprzeczny opis liczby cyfr; reguły wyrównania w [03](03-liczby-i-arytmetyka.md) §4 | [G 77] |
| P10 | Prawa strona `A (1,2,3) = 1 4 + 3/ 2 + 1` w przykładzie zasięgu `STRUKTURA` | druk nieczytelny/niespójny; obraz [G 83] pokazuje tę postać; nie wpływa na semantykę | [G 83] |
| P11 | M22: `F17A:U(9)` wylicza `A(0)…A(9)` (10 elementów), choć rezerwuje 9 | niespójność tekstu | [M22 39] |
| P12 | W2: `TABLICA (6) : DZETA` z 7 liczbami, a notatki C1 podają `TABLICA (7) : DZETA` | rozbieżne zapisy; pełny tekst C1 52+ nie przepisany | [W2 119; C1 notatki] |
| P13 | W2: indeksy `1, 2, 2, 4` vs obliczenie dla `1, 1, 2, 4` (74) | błąd druku; obraz potwierdza `1, 2, 2, 4` | [W2 100] |
| P14 | Czy tablice (`TABLICA`) mogą być argumentem `STRUKTURA`? | G 79 wymienia `TABLICA` jako dopuszczalną; brak przykładu | [G 79] |
| P15 | Czy zmiana struktury pola wpływa na wszystkie podpola? | Przykład 3 G sugeruje, że tak (`B` obejmuje `A`), brak formalnej definicji | [G 69, 81] |
