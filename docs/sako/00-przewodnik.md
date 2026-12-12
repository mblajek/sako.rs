# 00. Przewodnik programisty SAKO

Jak napisać i uruchomić program w SAKO (dialekt ZAM-41), bez czytania całej specyfikacji. Wszystkie programy z tego rozdziału zostały uruchomione w interpreterze `sako`, a wyniki są prawdziwe. Gotowe, dłuższe programy: [../../examples/](../../examples/README.md). Szczegóły i uzasadnienia są w rozdziałach 01–13; przy każdej sekcji stoi odsyłacz. Tu nie ma dowodów ze źródeł, tylko to, co wystarcza do pisania.

## 1. Minimalny program i uruchomienie

Program to ciąg zdań, **po jednym w wierszu**. Czołówka (`PROBLEM:`, `TRANSLACJA`…) nie jest potrzebna. Program kończy zdanie `KONIEC`, a po nim może stać wiersz `DANE` i dane dla `CZYTAJ`. Dla kompilatora wielkość liter i spacje nie mają znaczenia (poza tekstem i danymi), ale `sako` domyślnie wymaga źródła w KW6 wielkimi literami: bez polskich liter (`A◊` zamiast `Ą`), tabulatorów i znaków spoza KW6, także w komentarzach i w `TEKST`. Małymi literami piszesz z `--rygor Z:kw6`. Dane i wydruk idą przez konsolę `Kw6` (wydruk wielkimi literami; `--konsola`), zob. [docs/interpreter.md §4.5](../interpreter.md). Wiersz `K) …` to komentarz. Odsyłacze: [01 §2](01-przeglad.md), [02](02-leksyka-znaki-kody.md), [10 §1](10-system-translator.md).

```sako
K) SUMA LICZB OD 1 DO N
CALKOWITE : N,S,I
CZYTAJ : N
S=0
*) S=S+I
POWTORZ : I=1(1)N
TEKST :
SUMA =
DRUKUJ (4) : S
LINIA
KONIEC
DANE
10
```

```text
SUMA =   55
```

Uruchomienie (`sako` to program z `crates/sako-cli`, plik programu jest ostatnim argumentem):

```bash
sako suma.sako               # dane po wierszu DANE w pliku, a bez nich ze standardowego wejścia
sako -d dane.txt suma.sako   # dane z osobnego pliku (gdy program nie ma wiersza DANE)
sako --postmortem suma.sako  # na końcu wypisuje wartości zmiennych
```

Wiersz może być `DANE` albo `DANE:`. Jeśli program ma własne dane, `-d` i standardowe wejście są ignorowane. Błąd kończy działanie kodem 1, a komunikat idzie na standardowe wyjście błędów. Pozostałe opcje: [README](../../README.md#użycie).

### Format danych ([07 §4](07-wejscie-wyjscie.md))

- **Zmienna prosta:** jedna liczba **na jeden wiersz**. `CZYTAJ : A` czyta tylko pierwszą liczbę wiersza, a **reszta wiersza przepada** (nie trafi do następnego `CZYTAJ`).
- **Blok:** `CZYTAJ : *A` czyta wszystkie `n+1` elementów (kolejno od elementu zerowego). Liczby mogą stać w jednym wierszu albo w wielu, a po ostatniej musi być wiersz zawierający tylko `*`.
- Zmienna całkowita dostaje liczbę bez kropki (`12`), ułamkowa przyjmuje `12`, `12.`, `-0.5`, `1.5E3`.
- Brak liczby (albo brak wiersza `*`) to błąd `koniec danych w CZYTAJ (przyczyna 62)`.

```sako
CALKOWITE : N,I
BLOK (2) : A
CZYTAJ : N
CZYTAJ : *A
S=0
*) S=S+A(I)
POWTORZ : I=0(1)N-1
DRUKUJ (3,1) : S
LINIA
KONIEC
DANE
3
1.5 2
3
*
```

```text
  +6.5
```

## 2. Ściąga składni

### 2.1. Zapis programu ([02](02-leksyka-znaki-kody.md), [01 §4.3](01-przeglad.md))

- Jedno zdanie w wierszu. Dwukropek po słowie kluczowym jest opcjonalny (`CZYTAJ : N`, `CZYTAJ N`).
- **Etykieta** zaczyna się od cyfry i kończy `)`: `12) A=1`. Znaczące są 4 pierwsze znaki. Zdanie `NASTEPNY` w miejscu etykiety znaczy „następne zdanie”.
- **Nazwy zmiennych:** litery i cyfry, pierwsza litera; znaczące są 4 pierwsze znaki (`ALFA` i `ALFABET` to ta sama zmienna). Nazwy funkcji i podprogramów mają 3 znaczące znaki.
- Zmienna bez deklaracji jest ułamkowa. Przed pierwszym użyciem nie ma wartości, więc zawsze ją ustaw.
- Wiersz ma najwyżej 120 znaków. Plik źródłowy jest w UTF-8.

### 2.2. Przypisanie i wyrażenia ([04](04-wyrazenia.md), [05 §2](05-zdania.md))

```sako
A=2.5
B=A◊4
DRUKUJ (3,1) : B
K) POTEGA: 2*3 TO 2 DO TRZECIEJ
C=2*3
DRUKUJ (3,1) : C
LINIA
KONIEC
```

```text
 +10.0  +8.0
```

Kolejność działań od najmocniejszego:

| Poziom | Działanie | Uwaga |
|---|---|---|
| 1 | nawiasy, funkcje, `A(I)` | |
| 2 | `*` potęga | łączy od lewej: `2*3*2` = `(2*3)*2` = 64 |
| 3 | `◊` mnożenie (też `×`) | **`x` nie działa**: to nazwa zmiennej |
| 4 | `/` dzielenie | **słabsze od `◊`**: `8/2◊2` = `8/(2◊2)` = 2 |
| 5 | `-` odejmowanie | **mocniejsze od `+`**: `a+b-c` = `a+(b-c)` |
| 6 | `+` dodawanie | |

Najczęstsza pomyłka: **`*` to potęga, a nie mnożenie** (`I*I` to `I` do `I`).

Minus jednoargumentowy obejmuje **całe wyrażenie po nim**: `-2-3` to `-(2-3)` = 1, a `-B+2.` to `-(B+2.)`. Wolno go pisać tylko na początku wyrażenia albo w nawiasie (`2◊(-B)`); `2◊-3` jest błędem.

```sako
A=-2-3
DRUKUJ (3,1) : A
A=(-2)-3
DRUKUJ (3,1) : A
A=8/2◊2
DRUKUJ (3,1) : A
A=(8/2)◊2
DRUKUJ (3,1) : A
A=2*3*2
DRUKUJ (3,1) : A
LINIA
KONIEC
```

```text
  +1.0  -5.0  +2.0  +8.0 +64.0
```

Funkcje standardowe: `SIN COS EXP LN PWK` (pierwiastek) `ABS ENT` (część całkowita) `DIV MOD` (dzielenie całkowite i reszta) i inne, [04 §4](04-wyrazenia.md).

### 2.3. Typy ([03 §6](03-liczby-i-arytmetyka.md), [06 §2](06-deklaracje-i-pamiec.md))

- Domyślnie zmienne są **ułamkowe**. Zmienne całkowite deklaruje `CALKOWITE : lista` (zakres ±8388607). Deklaracja musi stać **przed pierwszym użyciem** nazwy. Spóźnioną deklarację interpreter domyślnie odrzuca błędem translacji; na maszynie powstawały wtedy dwie różne zmienne o tej samej nazwie, ułamkowa i całkowita ([06 §2.3](06-deklaracje-i-pamiec.md), G 65).
- Stała całkowita nie ma kropki (`5`), ułamkowa ma (`5.`, `0.5`). Zmienna całkowita dostaje tylko wartość, która jest liczbą całkowitą.
- `/` zawsze daje wynik ułamkowy (`4/2` to `2.0`). Dzielenie całkowite to `DIV(a,b)`, reszta to `MOD(a,b)`.
- Przypisanie ułamkowego do całkowitej **zaokrągla** (`I=7.5` daje 8, `I=-7.5` daje -8). Obcięcie to `ENT`.

```sako
CALKOWITE : I,J
I=7.5
DRUKUJ (3) : I
I=ENT(7.5)
DRUKUJ (3) : I
I=7/2
DRUKUJ (3) : I
J=DIV(7,2)
DRUKUJ (3) : J
J=MOD(7,2)
DRUKUJ (3) : J
LINIA
KONIEC
```

```text
   8   7   4   3   1
```

### 2.4. Warunek `GDY` ([05 §4](05-zdania.md), [04 §6](04-wyrazenia.md))

```
GDY a > b : etykieta1, INACZEJ etykieta2
GDY a = b : etykieta1, INACZEJ etykieta2
```

Są **tylko `>` i `=`**, obie etykiety są obowiązkowe (`NASTEPNY` wolno). Pozostałe relacje zapisuje się przez zamianę stron lub etykiet:

| Chcemy | Zapis (etykiety: tak / nie) |
|---|---|
| `A < B` | `GDY B > A : tak, INACZEJ nie` |
| `A <= B` | `GDY A > B : nie, INACZEJ tak` |
| `A >= B` | `GDY B > A : nie, INACZEJ tak` (dla całkowitych także `GDY A > B-1 : tak, INACZEJ nie`) |
| `A <> B` | `GDY A = B : nie, INACZEJ tak` |

Równość liczb ułamkowych bywa zawodna z powodu zaokrągleń; porównuj całkowite albo użyj `>` z marginesem.

```sako
CALKOWITE : A,B
A=3
B=5
GDY B > A : 1, INACZEJ 2
1) TEKST :
A<B
LINIA
2) GDY A = B : 4, INACZEJ 3
3) TEKST :
A<>B
LINIA
4) GDY A > B : 6, INACZEJ 5
5) TEKST :
A<=B
LINIA
6) STOP NASTEPNY
KONIEC
```

```text
A<B
A<>B
A<=B
```

### 2.5. Skoki ([05 §3, §5](05-zdania.md))

`SKOCZ DO e` skacze do etykiety. `SKOCZ WEDLUG a : e0, e1, e2` skacze do etykiety o numerze `a` z listy, licząc od zera (wartość spoza listy daje wynik nieokreślony, więc ją sprawdź). Każda użyta etykieta musi istnieć dokładnie raz.

```sako
CALKOWITE : I
CZYTAJ : I
SKOCZ WEDLUG I : 1, 2, 3
1) TEKST :
ZERO
LINIA
STOP 9
2) TEKST :
JEDEN
LINIA
STOP 9
3) TEKST :
DWA
LINIA
STOP NASTEPNY
KONIEC
DANE
1
```

```text
JEDEN
```

### 2.6. Pętla `POWTORZ` ([05 §6](05-zdania.md))

```
*) zdania ciała
POWTORZ : I = początek (krok) koniec
```

Wskaźnik `*)` stoi **przed** ciałem (zastępuje przypisanie `I = początek`), zdanie `POWTORZ` **po** ciele. Ciało wykonuje się co najmniej raz, a pętla kończy się po `I = koniec`. Zmienne pętli mogą być ułamkowe (`X=0.(0.1)1.`). Po pętli `I` zachowuje ostatnią wartość.

**Zagnieżdżenie:** gwiazdek ma być tyle, ile zdań `POWTORZ`, a parują się jak nawiasy, od wnętrza. Pierwsze `POWTORZ` po ciele zamyka **wewnętrzną** pętlę:

```sako
CALKOWITE : I,J
*) *) DRUKUJ (4) : I◊J
POWTORZ : J=1(1)4
LINIA
POWTORZ : I=1(1)3
KONIEC
```

```text
    1    2    3    4
    2    4    6    8
    3    6    9   12
```

Pętla z `GDY` i etykietami (z warunkiem na początku), zamiast `POWTORZ`:

```sako
CALKOWITE : I
I=20
1) GDY MOD(I,7) = 0 : 2, INACZEJ 3
3) I=I+1
SKOCZ DO 1
2) DRUKUJ (3) : I
LINIA
KONIEC
```

```text
  21
```

### 2.7. Deklaracje `BLOK` ([06 §3](06-deklaracje-i-pamiec.md))

`BLOK (n) : A,B` deklaruje tablice o **n+1** elementach (indeksy od 0 do n); `BLOK (m,n) : T` ma `(m+1)(n+1)` elementów, indeks `T(I,J)`. Elementy bloku mają ten sam typ co deklaracja `CALKOWITE` stojąca przed `BLOK`. Indeksów nikt nie sprawdza, więc nie wychodź poza zakres. Elementów nie zakładaj zerowych, zeruj je w pętli.

Deklarację `CALKOWITE : S` stawia się przed `BLOK (9) : S`, jeśli blok ma być całkowity (przykład w [examples/pierwsze.sako.md](../../examples/pierwsze.sako.md)).

### 2.8. Wejście i wydruk ([07](07-wejscie-wyjscie.md))

| Zdanie | Działanie |
|---|---|
| `CZYTAJ : A, B, *T` | czyta zmienne (po jednej liczbie na wiersz danych) i blok `T` (z `*` w danych) |
| `DRUKUJ (a) : x` | liczba **całkowita**, pole `a+1` znaków (spacja albo `-` na znak) |
| `DRUKUJ (a,b) : x` | liczba ułamkowa stałoprzecinkowa: `a` cyfr całkowitych, `b` po kropce, zawsze ze znakiem |
| `DRUKUJ (a,b,c) : x` | zmiennoprzecinkowa: `c` cyfr znaczących, po liczbie wykładnik `E+2␣` |
| `TEKST` | drukuje **następny wiersz programu** (bez wiodących spacji) |
| `SPACJA n` | `n` spacji |
| `LINIA`, `LINIA n` | koniec wiersza (`n` razy) |

- `DRUKUJ` **nie kończy wiersza**: potrzebna jest `LINIA`. Kilka wyrażeń na liście drukuje się jedno za drugim: `DRUKUJ (3) : I,J`.
- Typ musi pasować: `DRUKUJ (a)` tylko dla całkowitych (`I/2` jest ułamkowe, więc błąd), `(a,b)` także dla całkowitych (zamiana na ułamkowe).
- Liczba, która się nie mieści w polu, jest drukowana szerzej (całkowita) albo w postaci wykładniczej (ułamkowa).
- `TEKST : słowo` w jednym wierszu jest błędem; tekst musi być w następnym wierszu. Wiodące spacje się obcina, więc wcięcie robi `SPACJA`.

```sako
X=1234.5678
DRUKUJ (4,2) : X
LINIA
DRUKUJ (2,2) : X
LINIA
DRUKUJ (3,2,4) : X
LINIA
DRUKUJ (1) : 12345
LINIA
DRUKUJ (4) : 12
SPACJA 2
DRUKUJ (4) : -12
LINIA 2
TEKST :
KONIEC
LINIA
KONIEC
```

```text
+1234.57
+12.35E+2
+123.46E+1
 12345
   12    -12

KONIEC
```

### 2.9. Podprogram i funkcja ([08](08-podprogramy-i-rozdzialy.md))

Układ pliku: program główny, `STOP NASTEPNY`, podprogramy, `KONIEC`. Każdy podprogram kończy `WROC`. **Nie ma zmiennych globalnych**: podprogram ma własne zmienne i własne deklaracje, a dane przenoszą tylko argumenty i wyniki. Nie ma rekurencji.

- **Funkcja** (jeden wynik, używana w wyrażeniu): `PODPROGRAM : KW(X)`, wynik nadaje zdanie `KW()=wyrażenie` tuż przed `WROC`.
- **Formuła operacyjna** (wiele wyników): `PODPROGRAM : (R)=SRE(A,B)`, wywołanie `(R)=SRE(3.,4.)`.
- **Typ wyniku** całkowitego: zmienna wynikowa i argumenty muszą być zadeklarowane `CALKOWITE` **zarówno w programie głównym, jak i w podprogramie**. Typ argumentu aktualnego musi się zgadzać z typem formalnego.

```sako
Y=KW(3.)+1.
DRUKUJ (2,2) : Y
LINIA
(R)=SRE(3.,4.)
DRUKUJ (2,2) : R
LINIA
STOP NASTEPNY
PODPROGRAM : KW(X)
KW()=X◊X
WROC
PODPROGRAM : (R)=SRE(A,B)
R=(A+B)/2
WROC
KONIEC
```

```text
+10.00
 +3.50
```

Wynik całkowity (NWD algorytmem Euklidesa):

```sako
CALKOWITE : G,X,Y
X=12
Y=18
(G)=NWD(X,Y)
DRUKUJ (3) : G
LINIA
STOP NASTEPNY
PODPROGRAM : (G)=NWD(A,B)
CALKOWITE : G,A,B,T
1) GDY B = 0 : 2, INACZEJ 3
2) G=A
WROC
3) T=MOD(A,B)
A=B
B=T
SKOCZ DO 1
KONIEC
```

```text
   6
```

### 2.10. `STOP` i `KONIEC` ([05 §9–10](05-zdania.md))

`STOP NASTEPNY` kończy program (`STOP` bez etykiety jest błędem składni). Program główny, który ma podprogramy, **musi** kończyć się `STOP`, bo inaczej wykonanie wpadnie w pierwszy podprogram. `KONIEC` (też `KONIEC : 0`) jest ostatnim wierszem programu; dalej mogą stać tylko dane po wierszu `DANE`.

## 3. Typowe wzorce

**Stos zamiast rekurencji.** Stos to blok i licznik `S` (liczba elementów). Wstaw: `ST(S)=x`, `S=S+1`. Zdejmij: `S=S-1`, `x=ST(S)`. Pełny przykład (quicksort ze stosem przedziałów): [examples/quicksort.sako.md](../../examples/quicksort.sako.md).

```sako
K) ODWROCENIE KOLEJNOSCI TRZECH LICZB PRZEZ STOS
CALKOWITE : S,I,X
BLOK (9) : ST
S=0
*) CZYTAJ : X
ST(S)=X
S=S+1
POWTORZ : I=1(1)3
1) S=S-1
X=ST(S)
DRUKUJ (3) : X
GDY S = 0 : 2, INACZEJ 1
2) LINIA
STOP NASTEPNY
KONIEC
DANE
1
2
3
```

```text
   3   2   1
```

**Tablica dwuwymiarowa.** Deklaracja `BLOK (m,n)`, dwie zagnieżdżone pętle (wewnętrzna pierwsza):

```sako
CALKOWITE : I,J,T
BLOK (2,3) : T
*) *) T(I,J)=10◊I+J
POWTORZ : J=0(1)3
POWTORZ : I=0(1)2
*) *) DRUKUJ (3) : T(I,J)
POWTORZ : J=0(1)3
LINIA
POWTORZ : I=0(1)2
KONIEC
```

```text
   0   1   2   3
  10  11  12  13
  20  21  22  23
```

**Wyjście z pętli.** `POWTORZ` nie ma `BREAK`; wychodzi się skokiem do etykiety za pętlą. Poniżej pierwsze `I`, dla którego `I◊I > 50`:

```sako
CALKOWITE : I
*) GDY I◊I > 50 : 2, INACZEJ NASTEPNY
POWTORZ : I=1(1)100
2) DRUKUJ (3) : I
LINIA
KONIEC
```

```text
   8
```

**Sumowanie, maksimum.** Zeruj akumulator przed pętlą (`S=0`, jak w §1). Maksimum: `M=A(0)`, a w pętli `GDY A(I) > M : 1, INACZEJ NASTEPNY` i `1) M=A(I)`.

**Pętla po liczbach ułamkowych.** `POWTORZ : X=0.(0.1)1.` (11 razy, `X` jest ułamkowe). Dla wielu kroków sumuje się błąd zaokrągleń, więc zlicz kroki całkowitą zmienną.

### Wstawki SAS

Fragment programu można napisać w asemblerze ZAM-41: od zdania `JEZYK SAS : lista` do zdania `JEZYK SAKO` (wiersze między nimi to kod SAS, nie SAKO). Nazwy z listy to zmienne SAKO: nazwa bloku daje adres jego elementu zerowego, nazwa zmiennej prostej adres jej miejsca (wstawka widzi ją jako jedno słowo albo dwa, zależnie od `CALKOWITE`). Lista obowiązuje też w dalszych wstawkach. Inne identyfikatory to etykiety (`PETL)`), znaczą cztery pierwsze znaki.

```sako
CALKOWITE : N,S,A
BLOK (3) : A
N = 3
S = 0
JEZYK SAS : A,N,S
  UMB N
  UMA S
PETL) DOA A +
  SOB PETL
  PZA S
JEZYK SAKO
```

Działa: rozkazy z Dodatku E, liczby całkowite i ułamkowe, `=` oktalne, stałe tekstowe, `REZE` (stan trwa między wykonaniami w obrębie rozdziału), `*`, modyfikacja `+` i adresowanie pośrednie `*`, `SKO etykieta` (etykieta na końcu wstawki wychodzi z niej), `STO x` (x ≤ 399 kończy program z przyczyną x), błędy zmiennoprzecinkowe (`ZN`, `ZP`, `ZZ` jak w SAKO), wspólny wskaźnik nadmiaru z `GDY BYL NADMIAR`, `CKA` (klucze). Wstawka musi kończyć się przez wyczerpanie kodu albo skok do etykiety końcowej; skok poza nią to błąd.

**Makrorozkazy funkcji elementarnych** działają: `SCT (ARG,WYNIK,K)` (K z adresu słowa całkowitego: 0 sin, 4 cos, 10 tg, 16 ctg), `ARS (ARG,WYNIK,Q)`, `ART (ARG,WYNIK)`, `EXP (ARG,WYNIK,K)` (0: e^x, 4: 2^x), `LNX (ARG,Q,WYNIK)`, `PKS (ARG,WYNIK,Q,K)` (0: pierwiastek kwadratowy, 4: sześcienny), `PWN (ARG,WYNIK,N,Q)`. `ARG` i `WYNIK` to adresy liczb ułamkowych (z `+` i `*`: „adres lub adres adresu”), `Q` to adres skoku przy błędzie dziedziny (wynik zostaje bez zmian). Wyniki są bit w bit takie same jak funkcje SAKO. Za mało argumentów to błąd translacji 50, za dużo 47. Makrorozwinięcie zajmuje tu `1 + n` słów, więc nie używaj `* + n` obok makra. Nie ma: pozostałych makrorozkazów (np. `PISZ2`, `GAM`; błąd translacji 48), funkcji S (`.SS1`, błąd 54), `SDY`.

**Podprogram w SAS.** We wstawce w podprogramie nazwa formalna na liście oznacza adres jej pary słów w ramce [13 §5]: `F'` leży 2 słowa przed pierwszym parametrem, a każdy parametr (najpierw argumenty, potem wyniki) zajmuje 2 słowa. Blok przez nazwę to słowo `SKO baza +` (czytaj przez `PZA C*`, z `UEB`/`UMB` jako indeksem), argument prosty to jego wartość. Powrót: `WRO F'` (np. `WRO X-2` dla pierwszego parametru `X`); funkcja zwraca wartość w A (całkowita) albo A,M (ułamkowa). Pełny przykład: [examples/wstawka.sako.md](../../examples/wstawka.sako.md); projekt: [interpreter.md §3.7](../interpreter.md).

## 4. Najczęstsze błędy

Komunikaty interpretera (`sako: plik: wiersz N…`) i ich zwykła przyczyna. Numery `G:nn` i `[XX]` to kody translatora i błędów wykonania z [10](10-system-translator.md).

| Komunikat | Przyczyna |
|---|---|
| `nieoczekiwany znak po końcu zdania (jest „WITAJ”)` | `TEKST : witaj` w jednym wierszu; tekst ma stać w następnym |
| `oczekiwano „>”, „]” lub „=” w GDY (jest „:”)` | w `GDY` użyto `<`, `>=`, `<>`; przepisy w §2.4 |
| `STOP wymaga etykiety` | `STOP` bez `NASTEPNY` |
| `oczekiwano wyrażenia (jest „-”)` | `2◊-3`; zamiast tego `2◊(-3)` |
| `etykieta „2X3” zamiast wyrażenia` | `x` użyte jako mnożenie; pisz `◊` albo `×` |
| `błąd translacji 26: więcej gwiazdek niż zdań POWTORZ` | zbędne `*)` albo brak `POWTORZ` |
| `błąd translacji 10: POWTORZ bez wskaźnika zasięgu (gwiazdki)` | `POWTORZ` bez `*)` przed ciałem |
| `brak zdania z etykietą „5”` | skok do etykiety, której nie ma |
| `[BK] koniec danych w CZYTAJ (przyczyna 62)` | za mało danych: brak `*` po bloku, dwie liczby w jednym wierszu dla zmiennych prostych, brak wiersza `DANE` |
| `wartość drukowana przez DRUKUJ (a1) musi być całkowite` | `DRUKUJ (a)` dla liczby ułamkowej (np. `I/2`) |
| `przekroczono limit 50000000 kroków` | pętla bez końca (zwykle skok na etykietę przed ustawieniem licznika) |
| `[ZZ] dzielenie przez zero ułamkowe` | dzielnik zero |
| `błąd translacji 98: brak deklaracji BLOK lub PODPROGRAM SQRT` | nieznana funkcja (pierwiastek to `PWK`) |
| `błąd translacji 30: niezgodność typów argumentu A wywołania NWD` | argument aktualny ułamkowy, a formalny całkowity (brak `CALKOWITE` w programie głównym) |
| `stała całkowita „100000000” poza zakresem ±8388607 (błąd 4)` | za duża stała całkowita; zapisz ją z kropką |

Błędy po cichu (bez komunikatu): `I*I` jako „kwadrat” (to potęga), `BLOK (n)` jako `n` elementów (ma `n+1`), brak `LINIA` (wydruk skleja się w jednym wierszu), porównanie ułamków przez `=`, zmienna nieustawiona przed użyciem. Pełna lista pułapek: [01 §5](01-przeglad.md).

## 5. Gdzie dalej

| Potrzebuję | Czytaj |
|---|---|
| wszystkie zdania i priorytety | [01 §4](01-przeglad.md), [04](04-wyrazenia.md), [05](05-zdania.md) |
| `TABLICA`, `STRUKTURA`, bloki w podprogramach | [06](06-deklaracje-i-pamiec.md), [08 §4](08-podprogramy-i-rozdzialy.md) |
| formaty wydruku, oktalne, wiersze znaków | [07](07-wejscie-wyjscie.md) |
| rozdziały, bęben, taśmy | [08 §6](08-podprogramy-i-rozdzialy.md), [09](09-beben-tasmy.md) |
| czołówka, kody błędów, post mortem | [10](10-system-translator.md) |
| wstawki SAS | [13](13-wstawki-sas.md) |
| gotowe programy | [../../examples/](../../examples/README.md), [../../tests/from-books/](../../tests/from-books/README.md) |
