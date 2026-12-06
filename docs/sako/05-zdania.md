# 05. Zdania sterujące i przypisania

Rozdział opisuje zdania, które decydują o kolejności wykonywania programu (`SKOCZ DO`, `GDY …`, `SKOCZ WEDLUG`, `POWTORZ`, `STOP`, `KONIEC`) oraz zdanie przypisujące (zwykłe i wielokrotne). Zdań wejścia-wyjścia (`DRUKUJ`, `CZYTAJ` itd.) tu nie opisujemy, patrz [07-wejscie-wyjscie.md](07-wejscie-wyjscie.md). Typy, zaokrąglanie przy przypisaniu i nadmiar są w [03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md) (§ 6.3, § 7.1). Wyrażenia i relacje w `GDY` są w [04-wyrazenia.md](04-wyrazenia.md) (§ 6). Rozdziały programu, `ROZDZIAL` i `IDZ DO ROZDZIALU` są w 08.

**Główne źródła.** ZAM-41: G PDF 17–19, 42–43, 60–63 (leksyka i przypisanie), 84–108 (zdania sterujące), 212, 219–220 (`KONIEC`), 325–333 (Dodatki C, D), 378–381 (błędy translacji); uzupełniająco SB § 14–19 (PDF 43–63) i JL § 8.2.14–8.2.24 (PDF 86–93). ZAM-2: W2 PDF 102–103, 113–114, 124–137, 189–198 (gramatyka), 59–95 (przykłady), C1 PDF 27–28 oraz — wyłącznie z notatek niepełnych — C1 druk 53–64 (`_notatki_niepelne/cz1_b.md`). M22: tylko różnice (PDF 15–16, 24–27, 36–38).

**Konwencje.** W tym rozdziale „zdanie” = „rozkaz” w terminologii ZAM-2; „etykieta” (ZAM-41) = „numer” (ZAM-2). W cytatach z G etykiety zapisano `e1, e2`; w ZAM-2 `α, β`. Kreski `--------` w przykładach to pominięte zdania, tak jak w druku. W cytatach pisownię słów kluczowych zachowano bez ogonków (`POWTORZ`, `BYL`), chyba że druk ma ogonki.

---

## 1. Budowa zdania i programu w zakresie potrzebnym do sterowania

### 1.1. Zdanie a wiersz

Szczegóły znaków i wierszy są w rozdz. 02. Tu tylko to, od czego zależy parsowanie zdań sterujących.

| Reguła | Dialekt | Źródło | Pewność |
|---|---|---|---|
| Program składa się z ciągu zdań; zdanie zaczyna się od zwrotu (np. `GDY`), zwrot stoi zawsze na początku zdania, jeśli zdanie go ma (przypisanie nie ma zwrotu). | ZAM-41 | G 21 | [pewne] |
| „Wiersz programu nie może zawierać więcej niż 120 znaków istotnych.” Wiersze puste (same znaki nieistotne) translator pomija. | ZAM-41 | G 17 | [pewne] |
| „Każde zdanie języka SAKO musi zajmować całkowitą ilość wierszy”: jedne zdania mieszczą się w jednym wierszu, inne mogą mieć listę przenoszoną, inne (`TABLICA`, teksty) z założenia zajmują wiele wierszy. | ZAM-41 | G 19 | [pewne] |
| Przeniesienie: „Translator traktuje następny wiersz programu jako dalszy ciąg zdania poprzedniego, jeżeli trzy znaki: `,-` i nowa linia (NL) kończą poprzedni wiersz.” Przy opisie każdego zdania G mówi, czy „listę można przenosić”. Dotyczy to z naszych zdań tylko `SKOCZ WEDLUG` (lista etykiet). | ZAM-41 | G 19, 89 | [pewne] |
| Zdań `GDY`, `SKOCZ DO`, `POWTORZ`, `STOP`, `GDY KLUCZ`, `GDY BYL NADMIAR` nie wolno przenosić (brak uwagi „listę można przenosić”). | ZAM-41 | G 84–107 | [wniosek] z braku uwagi |
| Dwa zdania w jednym wierszu są błędem: `A=C+1; B=A` — „każde zdanie musi zaczynać się od nowego wiersza”. Zdanie przypisujące nie może być przenoszone (przykład z trzema wierszami zaczynającymi się od `+`). | ZAM-41 | G 63 | [pewne] |
| Błąd translacji nr 2: „Wiersz pobrany przez translator nie został rozpoznany jako zdanie języka SAKO; separatorem w SKOCZ WEDLUG nie jest przecinek; element zdania nie jest etykietą mimo, że być nią powinien”. | ZAM-41 | G 378 | [pewne] |
| „Każde wyrażenie SAKO rozpoczyna się od nowego wiersza. Ilość wierszy zajętych przez zdanie wynika wyłącznie z jego budowy. Naogół zdania SAKO zamykają się w jednym wierszu.” (w druku „wyrażenie”; z kontekstu chodzi o zdanie). | ZAM-2 | C1 28 | [pewne] |
| „Formuła arytmetyczna nie może zajmować więcej, niż jeden wiersz formularza.” | ZAM-2 | W2 137 | [pewne] |
| Koniec wiersza: w starej wersji języka (ZAM-2) znak CR, w ZAM-41 znak LF. Wpływa tylko na liczenie wierszy w `TEKST` i `TEKST WIERSZY`. | ZAM-2 ↔ ZAM-41 | G 326 (Dodatek C f) | [pewne] |
| W M22 w jednym wierszu może stać kilka rozkazów, np. `Y=0       L=1`, `CZLICZBE A  CZLICZBE B  CZLICZBE C`, `LINIA 1 STOP`, oraz `DLA M=1:2:99` / `Y=Y+L/M     L=-L` / `POWTORZ M`. | M22 | M22 15–16, 24–27 | [pewne], różnica |

**Zdania warunkowej translacji (ZAM-41).** Zdanie można poprzedzić apostrofem `'` lub znakiem `?`. Wtedy „w normalnych warunkach zdania takie nie podlegają translacji”; zdanie czołówki `URUCHAMIANIE` zmienia to. Przykład z G: `'DRUKUJ (2,3) : Z * 2` i `?DRUKUJ (2,4) : ALARM`. [G 221] [pewne]. Dla interpretera: w trybie normalnym wiersz zaczynający się od `'` lub `?` jest pomijany jak komentarz. Szczegóły w rozdz. 10.

### 1.2. Kolejność wykonywania

> „Również wykonywanie się zdań (wykonywanie programu wynikowego utworzonego ze zdań) jest zgodne z kolejnością wypisania, poczynając zawsze od pierwszego zdania w rozdziale. Kolejność ta może być tylko zmieniona przez zdanie sterujące.” [G 60] (ZAM-41)

> „pierwszym rozkazem, wykonanym przez maszynę jest pierwszy rozkaz, wypisany w programie; po wykonaniu dowolnego rozkazu, który nie jest rozkazem sterującym, maszyna przechodzi do rozkazu następnego, to jest najbliższego w kolejności wypisania; przejście do rozkazu o innej kolejności wypisania nastąpić może tylko po rozkazach sterujących” [C1 27] (ZAM-2)

Pewne dodatkowe fakty:

- Deklaracje i zdania opisujące nie są wykonywane; „kolejność, w jakiej program jest analizowany przez translator, jest zgodna z kolejnością napisania zdań w programie źródłowym”, więc deklaracje muszą stać przed zdaniami, które z nich korzystają [G 60] [pewne]. W ZAM-41 zdanie bywa „wykonujące się”, „opisujące” albo „wykonujące się i opisujące” [G 19].
- Wykonywanie „od pierwszego zdania w rozdziale” oznacza: od pierwszego zdania **programu głównego** rozdziału. Podprogramy leżą za programem głównym [G 19, 192–193; W2 70: „Podprogram, zgodnie z regułami, umieszczony został na końcu tego rozdziału po programie głównym”] (szczegóły w 08).
- „Ostatnim zdaniem programu musi być zdanie KONIEC” [G 19; W2 114; C1 27]. Samo `KONIEC` nie jest zdaniem wykonywanym w znaczeniu skoku, patrz § 10 i pytanie otwarte P1.
- „Ostatnim wykonanym rozkazem jest rozkaz STOP, sygnalizujący zakończenie wykonywania programu i zatrzymanie się maszyny.” [C1 27] (ZAM-2); „Zdanie to musi być ostatnim wykonywanym zdaniem programu” [G 107] (ZAM-41).

### 1.3. Etykiety

#### ZAM-41

Dosłownie [G 42]:

> „Etykieta - jest to ciąg liter i cyfr zaczynający się od cyfry. Ciąg powinien zawierać przynajmniej jeden znak. Maksymalna długość etykiety zależy tylko od długości wiersza.”
> „W etykiecie, która składa się z więcej niż czterech znaków, identyfikujące są tylko pierwsze cztery, pozostałe zaś są pomijane.”

Użycie [G 42–43] [pewne]:

1. Etykieta jest parametrem zdania sterującego. Zamiast etykiety wolno wszędzie napisać `NASTEPNY`: „NASTEPNY zastępuje etykietę, gdy ta dotyczy zdania bezpośrednio napisanego po omawianym zdaniu sterującym”.
2. Etykieta może stać przed zdaniem i wtedy „wskazuje miejsca programu wyszczególnione przez odpowiednie zdanie sterujące”.
3. Etykieta (lub ciąg etykiet) stoi w wierszu poprzedzającym zdanie albo w tym samym wierszu, z lewej strony zdania.
4. „Zawsze po każdej etykiecie musi wystąpić nawias okrągły zamykający” (`1A)`).
5. Kilka etykiet przed zdaniem dotyczy tego samego zdania.
6. Etykieta przed zdaniem, które „nie tworzy części programu wynikowego” (np. `CALKOWITE`), „dotyczy najbliższego zdania, które tworzy ciąg rozkazów w programie wynikowym”.
7. Etykiet nie wolno pisać przed `ROZDZIAL` i `JEZYK SAKO`. Wolno pisać etykiety, do których nic się nie odwołuje.
8. Spacje są nieistotne (`1 ALA` ≡ `1ALA`); `1ALARM` ≡ `1ALA`.

Przykłady z G 43:

| Etykieta | Ocena | Uwaga w druku |
|---|---|---|
| `1`, `1A` | poprawna | |
| `1ALARM` | poprawna | „równoważna etykiecie 1ALA” |
| `1 ALA` | poprawna | „równoważna etykiecie 1ALA; spacja jest nieistotna” |
| `1.` | błędna | „zawiera kropkę” |
| `A12` | błędna | „zaczyna się od litery” |

W G 106 występują etykiety `1 KLUCZ)` i `2 KLUCZ)` (po usunięciu spacji `1KLU` i `2KLU`, różne). Błędy translacji powiązane z etykietami [G 380–381]: 75 „Etykieta poprzedzająca zdanie już poprzednio wystąpiła przed innym zdaniem”; 95 „Etykieta użyta w zdaniu nie poprzedza żadnego ze zdań (brak etykiety)”. Zasięg unikalności (cały program, rozdział czy podprogram) G nie podaje, patrz P2.

#### ZAM-2

- „Numer … jest to symbol, służący do oznaczania rozkazów SAKO. Numer wypisuje się z lewej strony rozkazu, oddzielając go od rozkazu nawiasem zamykającym… Nie jest konieczne, aby wszystkie rozkazy programu były opatrzone numerami. Dwa rozkazy mogą być opatrzone tymi samymi numerami jedynie wówczas, gdy rozkazy te nie występują wewnątrz tego samego podprogramu lub tego samego rozdziału.” Forma: „Ciąg liter, cyfr i spacji rozpoczynający się od cyfry. Własność identyfikującą posiadają cztery pierwsze znaki, nie licząc spacji.” [W2 102–103] [pewne]. Przykłady: `1`, `1 WYJŚCI[?]`, `2BC`, `789`, `3XG5`.
- Gramatyka: `numer ::= cyfra | numer litera | numer cyfra` (bez spacji), `zdanie ::= [numer] ) {rozkaz | zdanie powtórz | deklaracja | komentarz}` [W2 189, 197] [pewne].
- W ZAM-2 unikalność jest więc ograniczona do podprogramu lub rozdziału [W2 103] [pewne].

#### Różnice w etykietach

| Cecha | ZAM-41 | ZAM-2 | M22 |
|---|---|---|---|
| Nazwa | etykieta | numer | etykieta |
| Postać | cyfra, potem litery i cyfry, 4 znaki identyfikują | to samo (spacje wolno wpisać, nie liczą się) | nazwa zaczynająca się od litery „różnej od F”, zakończona `)`, np. `ET)`, `POCZ)`, `LICZ)` [M22 16] |
| Zasięg | niepodany (P2) | podprogram / rozdział [W2 103] | niepodany |
| `NASTEPNY` | tak | tak | zamiast etykiety w `GDY a:b SKOCZ DO m:n:p` wpisuje się `0` = następny rozkaz [M22 24–25] |

#### Gwiazdki przed etykietą

Gwiazdka (`*`) przed etykietą należy do składni wskaźnika zasięgu powtarzania, nie do samej etykiety. Pełna zasada jest w § 6.2. Skrót: `* * 1A)` ≡ `1A)* *` ≡ `1A)*)*)` [G 91]. Zdanie po etykiecie z gwiazdką `*4)` ≡ `4) I = 0` w przykładzie G 96. W ZAM-2 gwiazdkę stawia się „z lewej strony numeru α” (`* 6)`), a przy zdaniu bez numeru samo `*)` [W2 127–128].

---

## 2. Zdanie przypisujące

### 2.1. Zwykłe (arytmetyczne)

**Postać ogólna (ramka G 61):**

```
a = b
gdzie: a jest zmienną (prostą, indeksowaną, elementem tablicy),
       b jest wyrażeniem arytmetycznym.
```

**Semantyka (ZAM-41):** „oblicz wartość wyrażenia arytmetycznego stojącego po prawej stronie znaku równości i przypisz (nadaj) tę wartość zmiennej stojącej po lewej stronie. Znak równości w zdaniu arytmetycznym przypisującym ma odmienne znaczenie od ogólnie przyjętego (np. w algebrze). Zdanie przypisujące można czytać: a „staje się równe” b” [G 61] [pewne].

Konwersje typu przy przypisaniu (tabela G 61, szczegóły w 03 § 6.3):

| typ a \ typ b | całkowite | ułamkowe |
|---|---|---|
| całkowite | bez zmian | zamiana ułamkowej na całkowitą: zaokrąglenie do całości, potem pominięcie części ułamkowej; przy przekroczeniu zakresu wartość błędna i wskaźnik nadmiaru stałoprzecinkowego = TAK |
| ułamkowe | zamiana całkowitej na ułamkową bez zmiany wartości | bez zmian |

[G 61–62] [pewne]. ZAM-2 [W2 137, „Reguły”]: jeśli A całkowita, a B ułamkowe — „wartość wyrażenia B, zaokrągloną do liczby całkowitej”; jeśli A ułamkowa, a B całkowite — „wartość B sprowadzona do postaci ułamkowej, zgodnie z aktualnie ustaloną skalą” [pewne]. Dla ZAM-2 dodatkowo: „Znak =, występujący w formule, różni się znaczeniem od ogólnie przyjętego w matematyce; w formule określa on nie równość, lecz zmianę dotychczasowej wartości zmiennej” [W2 137]. Lewa strona w ZAM-2: „zmienna ułamkowa lub całkowita, prosta lub indeksowana” [W2 137]. Gramatyka: `formuła arytmetyczna ::= nazwa [( wyr.arytm. {, wyr.arytm.} )] = wyr.arytm.` [W2 192, def. 13].

**Przykłady poprawne (G 62)** — z komentarzami z druku:

```
A = 7.6          (nadanie zmiennej A wartości równej 7.6)
I = A            (ponieważ wartość A jest równa 7.6, to zmienna I otrzyma wartość równą 8)
A = I + 1        (wartość wyrażenia (I+1) jest całkowita i równa 9; nowa wartość zmiennej A (po zmianie typu) będzie równa 9.)
A = A + 7        (zwiększanie wartości A o 7.)
I1=10 * 8./10 * 6.   (po wyliczeniu wartości wyrażenia ułamkowego wynik jest zamieniany na postać całkowitą i przesyłany do I1)
X = - X          (zmiana znaku wartości zmiennej)
E (I,J) = E (I,J) / 3
S = S + A (I,J) ◊ B (J,K)
I = 7.5          (I otrzyma wartość 8)
```

(Założenie: `I`, `I1` zadeklarowane `CALKOWITE`, `A`, `X`, `E`, `S` ułamkowe.)

**Przykłady błędne (G 63):**

| Zapis | Powód w druku |
|---|---|
| `A=B = C+1` | „B=C+1 nie jest wyrażeniem arytmetycznym; można napisać: `A=C+1` i `A=B`” (przypisania łańcuchowego nie ma) |
| `A=C+1; B=A` | „każde zdanie musi zaczynać się od nowego wiersza” |
| `A = (1+X) * 7` / `+ (1+X) * 6 +` / `+ (1+X) * 5` | „zdań arytmetycznych przypisujących nie wolno przenosić” |
| `I = 10 * 8/102` | „potęga 10^8 jest całkowita i przekracza zakres; wynik będzie niepoprawny” (zapis w druku niejasny: zapewne `10 * 8 / 10 * 2`, `[?]`) |
| `M = 77.44.22.00+B` | „stałe oktalne nie mogą występować w wyrażeniach arytmetycznych” |

Nie ma w źródłach osobnych zdań przypisujących: `A [ B` (przypisanie logiczne ZAM-41, G 128 i Dodatek D PDF 328, tu bez opisu), `A ≡ B` (formuła bulowska ZAM-2, W2 137–138), `F( ) = B` (wartość funkcji definiowanej, w podprogramie), `F( ) [ B`. Należą do rozdz. 04 (§ 5), 06 i 08. Spis G (Dodatek D, PDF 328) podaje cztery postacie zdania przypisującego: `A = B` (str. 75), `A [ B` (str. 128), `A(= I,...,=N) = B` (str. 87), `F( ) = B` (str. 195) oraz `F( )[ B` (str. 198).

**Kolejność:** prawa strona jest obliczana w całości, potem następuje zapis do lewej (np. `A = A + B` używa starej wartości `A`, JL 86–87: „pozostaw w komórce A to co w niej tkwi i dołóż zawartość z komórki B”) [pewne]. Kolejność obliczania indeksów lewej strony względem prawej nie jest opisana, patrz P3.

### 2.2. Zdanie przypisujące wielokrotne (ZAM-41)

Tylko w ZAM-41. ZAM-2 nie ma takiego zdania: gramatyka W2 192 zna wyłącznie `nazwa[(...)] = wyr.arytm.` [wniosek z braku, W2 192 i spisu zdań C1/W2]. G wymienia je jako „ZDANIE PRZYPISUJĄCE WIELOKROTNIE” [G 99–102; Dodatek D, G 328 „A(= I,...,=N)= B”, str. 87].

**Postać ogólna (G 99):**

```
z ( l1 , l2 , ... , ln ) = w          gdzie każdy indeks jest jednym z:
        li         (wyrażenie arytmetyczne całkowite)
        =ii        (zmienna kontrolująca poprzedzona znakiem równości)

z   jest nazwą bloku (tablicy, struktury),
li  to indeksy-wyrażenia arytmetyczne całkowite,
ii  to zmienne proste całkowite zwane zmiennymi kontrolującymi,
w   jest wyrażeniem arytmetycznym.
```

(W ramce druku wzór ma postać „{ l_i | =i_i }” w klamrze; przy drugim składniku „=i2” w pozycji pierwszej to prawdopodobna literówka za „=i1” [G 99, `[?]`].)

**Definicja przez rozwinięcie (G 99–100):** niech `d1…dn` to zakresy indeksów bloku `z`, a `r1…rn` to zmienne całkowite „o postaci niemożliwej do napisania przez programistę”. Dla każdej pozycji listy, od lewej:

- jeżeli stoi wyrażenie `li`: napisz zdanie przypisujące `ri = li`;
- jeżeli stoi `=ii`: napisz w kolejnym wierszu wskaźnik zasięgu powtarzania `*)`.

Następnie zdanie wielokrotne zamienia się w zwykłe `z ( r1 | i1 , ... , rn | in ) = w` (na pozycjach z wyrażeniem stoi `ri`, na pozycjach z `=ii` stoi `ii`), a potem, „poczynając od końca listy indeksów”, dla każdej zmiennej kontrolującej pisze się `POWTORZ : ii = di (-1) 0`.

Przykład z druku:

```
z (l1, = i2, = i3) = w
```

jest równoważne:

```
r1 = l1
*)
*)
z (r1, i2, i3) = w
POWTORZ : i3 = d3 (-1)  0
POWTORZ : i2 = d2 (-1)  0
```

Po założeniu, że w `li` nie ma zmiennych kontrolujących (druk: „założenie może być nieco łagodniejsze”), zdanie `ri = li` można pominąć:

```
*) *) z (l1, i2, i3) = w
   POWTORZ : i3 = d3 (-1)  0
   POWTORZ : i2 = d2 (-1)  0
```

Wnioski z definicji [G 100–101]:

1. Zmienne kontrolujące muszą być różne, bo inaczej powstają zawierające się zasięgi z tą samą zmienną sterującą (zakaz z § 6.6, punkt 5).
2. Jeżeli na liście indeksów są **tylko** zmienne kontrolujące, zdanie nadaje wartość wszystkim elementom bloku.
3. Jeżeli nie ma zmiennych kontrolujących, to zdanie jest zwykłym zdaniem przypisującym.
4. Jeżeli wyrażenia indeksowe zawierają zmienne kontrolujące, trzeba stosować pełną definicję, nie uproszczoną.
5. „Kolejność powtarzania i zmiany wartości zmiennych kontrolujących nie mają znaczenia” w większości zastosowań, ale zmienne „przyjmują wszystkie możliwe wartości od zera do wartości zakresów indeksów zadeklarowanych lub obliczonych przy pomocy zdań BLOK, STRUKTURA, TABLICA”.

**Konsekwencje definicji** [wniosek, z rozwinięcia G 100]:

- Zakres każdej zmiennej kontrolującej to `0 … d` (z deklaracji bloku, nie z wyrażenia) i licznik **maleje** od `d` do `0`; **ostatnia** zmienna kontrolująca na liście zmienia się najszybciej (jej `POWTORZ` jest pierwszy, czyli wewnętrzny).
- Po zakończeniu zmienne kontrolujące mają wartość `0` (patrz § 6.4).
- Zdanie `ri = li` jest wykonywane raz, **przed** pętlami, więc `li` nie może zależeć od zmiennych kontrolujących (przykład błędny 4 poniżej).

**Przykłady poprawne (G 101–102)** — z komentarzami z druku:

```
1) CALKOWITE: I
   BLOK (4) : A
   A (=I) = 0                       równoważne:   *)A (I) = 0
                                                  POWTORZ : I = 4 (-1)  0

2) CALKOWITE : I,J
   BLOK (3,4) : A,B,C,D
   A (=I,=J) = 0                    (przesłanie zer do wszystkich elementów bloku A)
   B (2,=J) = 1                     (nadanie wszystkim elementom wiersza 2 wartości równej 1)
   C (=I,1)  = I                    (nadanie kolejnych wartości 0,1,2,3 kolejnym elementom kolumny 1 macierzy C)
   D (=J, =I) = A (J,I) + B (J,I)   (każdy element macierzy D otrzyma wartość równą sumie odpowiednich elementów macierzy A i B)

3) CALKOWITE : I, J
   BLOK (3,3) : A
   A (= I, I) = I
```

Rozwinięcie przykładu 3 wg druku [G 102]:

```
  *) r2 = I
     A (I,r2) = I
     POWTORZ : I = 3 (-1)  0
```

czyli `*)A (I,I) = I` / `POWTORZ : I = 3 (-1) 0`; podstawienie `r2 = I` było możliwe, „gdyż zdanie r2 = I oraz A (I,r2) = I znajdują się wewnątrz zakresu POWTORZ”. Efekt: `A(k,k) = k` dla `k = 3,2,1,0`.

**Przykłady błędne (G 102):**

```
4) CALKOWITE : I
   BLOK (3,3) : A
   A (I, =I) = I
```

Rozwinięcie: `r1 = I` / `*)A (r1,I) = I` / `POWTORZ : I = 3 (-1) 0`. Błąd: „w zdaniu r1 = I zmienna I jest nieokreślona gdyż pozostaje poza zakresem zdania POWTORZ”.

```
5) CALKOWITE : I,J
   BLOK (3,3) : A
   A (=I, =I) = 0     (identyczne zmienne kontrolujące)
```

---

## 3. SKOCZ DO

**Postać ogólna (G 84):**

```
SKOCZ DO [:] e1
gdzie : e1 jest etykietą.
Znak dwukropka można pominąć
```

**Semantyka:** „Zdanie to powoduje, że zostanie przerwana normalna kolejność wykonywania programu i jako następne będzie wykonywane zdanie poprzedzone etykietą e1 (zostanie wykonany skok do e1). Zamiast mówić: «będzie wykonane zdanie poprzedzone etykietą e1» będziemy często mówić krócej: «wykona się zdanie e1»” [G 84] [pewne].

**Przykłady (G 84):**

```
SKOCZ DO 1A     (po wykonaniu tego zdania, jako następne wykona się zdanie A=3)
...
1A) A=3

SKOCZ DO : NASTEPNY     (to zdanie nie zmienia kolejności wykonania programu)
```

Dopuszczalne `SKOCZ DO NASTEPNY` jako zdanie puste [G 84]. G Dodatek D: „1E - etykieta lub słowo NASTEPNY” [G 329].

**ZAM-2** [W2 124; W2 189–191]: `SKOCZ DO α`; „Rozkaz powoduje przejście do rozkazu o numerze α”. „Zamiast numeru α … można napisać słowo NASTEPNY; rozkaz SKOCZ powoduje wówczas przejście do rozkazu wypisanego w najbliższej kolejności /staje się rozkazem nieefektywnym/.” Dwukropka w ZAM-2 nie ma: W2 124 podaje `SKOCZ DO 3`, `SKOCZ DO 5F`, a gramatyka W2 191 (def. 8): `SKOCZ { DO {numer | NASTEPNEGO} | WEDŁUG … }`. Wariant „NASTEPNEGO” w gramatyce to prawdopodobnie błąd druku, tekst na s. 124 mówi `NASTEPNY` [sprzeczność drobna; jedno źródło dla postaci z -EGO].

**M22:** `SKOCZ DO ET` z etykietą-nazwą; to samo słowo kluczowe, ale `GDY` ma inną postać (§ 4.4) [M22 16, 24–25].

SB (ZAM-41): § 15 „Skok bezwarunkowy”: `GDY A ]0 : NASTEPNY, INACZEJ 5` / `S=A` / `SKOCZ DO 6` / `5) S = -A` / `6) ----`; „rozkaz, który każe maszynie prowadzić dalsze obliczenia począwszy od rozkazu o numerze 6)” [SB 47–48].

---

## 4. GDY a > b, GDY a = b

### 4.1. ZAM-41

**Postać ogólna (G 85, 87):**

```
GDY a { > } b : e1, INACZEJ e2
      { ] }

GDY a = b : e1, INACZEJ e2

gdzie: a i b są wyrażeniami arytmetycznymi,
       e1, e2 są to etykiety.
```

**Semantyka `>` [G 85]:** „Zdanie to powoduje obliczenie wartości wyrażenia arytmetycznego a następnie obliczenie wartości wyrażenia arytmetycznego b i porównanie ich. Jeżeli wartość wyrażenia a jest większa od wartości wyrażenia b, to następnym zdaniem wykonywanym będzie zdanie poprzedzone etykietą e1, w przeciwnym przypadku będzie wykonane zdanie poprzedzone etykietą e2.” „Jeżeli wyrażenia a i b są różnych typów to przed porównaniem, wartość wyrażenia całkowitego jest sprowadzana do postaci ułamkowej.” „Jeżeli oba wyrażenia mają wartości równe zero, to niezależnie od znaków (zera mogą być dodatnie i ujemne) uważa się relację za niespełnioną.” „Znaki > i ] są równoważne i można używać dowolnego z nich.” [pewne]

**Semantyka `=` [G 87]:** jak wyżej; „W przypadku gdy oba wyrażenia mają wartości równe zero, relacja jest spełniona niezależnie od ich znaków. Ze względu na akumulację błędów przy liczeniu wartości wyrażeń arytmetycznych ułamkowych, warunek a = b (dla ułamkowego a lub b) może nie być nigdy spełniony.” [pewne]

Kolejność obliczania: najpierw `a`, potem `b` [G 85] [pewne]. Typ całkowity `a` w porównaniu z ułamkowym `b` jest przed porównaniem zamieniany na ułamkowy [G 85, 87].

Brak relacji `<`, `≥`, `≤`, `≠`: SB 44: „Warunek może być nierównością, przy czym dopuszczalny jest tylko znak ] (a nie <). Warunek może być także równością (znak = )” [pewne]. Odwrócone porównanie zapisuje się przez zamianę stron (`GDY b > a`) [wniosek]; „≥” jako `GDY b > a : e_fałsz, INACZEJ e_prawda` (dla dwóch zer `>` jest niespełnione, więc wybrana zostaje gałąź „prawda”, jak przy `≥`) [wniosek].

**Obie etykiety są obowiązkowe:** postać ogólna ma zawsze `e1, INACZEJ e2` i `NASTEPNY` jest tu „etykietą” (G 42). Nie ma w G postaci bez `INACZEJ`. Błąd składni jest zgłaszany jako błąd 2 lub 20 [G 378–379] [pewne]. Typowa idiomatyczna postać: `GDY … : NASTEPNY, INACZEJ 5` (jedno z dwóch).

**Przykłady G (85–88):**

```
GDY A > .07 : 1, INACZEJ 2
GDY SIN (X) > 0 : NASTEPNY, INACZEJ 1A
GDY A-B/C=0 : 77, INACZEJ NASTEPNY
GDY DOKL (I,J) = EPSYLON : 1, INACZEJ 2
```

Przykład 3 do `>` (maksimum z bloku A) [G 86]:

```
CALKOWITE : I
BLOK (7) : A
---------
I=0                          (ustawienie wartości początkowej)
3)  Z = A ( I)               (najpierw Z = A (0))
2)  I = I + 1                (zwiększenie wartości I o 1)
GDY I > 7 : 1,  INACZEJ NASTEPNY
GDY A (I) > Z : 3, INACZEJ 2
1) ---------                 (zdanie 3 zostanie wykonane tylko wtedy, gdy element A (I) jest większy od wszystkich poprzednich)
```

Przykład 3 do `=` (zerowanie bloku A) [G 88]:

```
CALKOWITE : I
BLOK (4) : A
I=0                          (nadanie wartości początkowej)
1) A (I) = 0                 (nadanie wartości zero zmiennej indeksowanej)
GDY I = 4 : 2, INACZEJ NASTEPNY
I=I+1                        (zwiększenie wartości I o 1)
SKOCZ DO 1                   (przejście do wykonania zdania 1)
2) ----------
```

„Ten przykład ilustruje jak można przy pomocy zdania GDY A=B spowodować wielokrotne wykonanie odcinka programu. Powyższy kawałek programu powoduje nadanie wartości początkowych równych zero wszystkim zmiennym bloku A” [G 88]. (Zmienne `A(0)…A(4)`, pięć elementów.)

### 4.2. SB i JL (ZAM-41)

- SB: „Forma rozkazu GDY: `GDY warunek : numer rozkazu, INACZEJ numer rozkazu`”; w druku SB mniejsze/większe zapisuje `]` (np. `GDY DELTA ] 0 : 1, INACZEJ 2`); w tabeli § 30 objaśnienie: pierwszy numer „jeśli A>B”, drugi „jeśli A≤B” [SB 44, 91] [pewne]. Przestroga: „Warunku równości nie należy stosować do liczb ułamkowych… Np. równość 0.1 + 0.1 + 0.1 = 0.3 nie jest spełniona ściśle w układzie dwójkowym” [SB 45].
- JL § 8.2.21: `GDY A > B : α, INACZEJ β`: „Gdyby nie było rozkazu SKOCZ DO 6, wówczas maszyna przeszłaby do wykonywania automatycznie rozkazu nr 5” [JL 91]; w ramce JL zdanie urwane po `INACZEJ`, bez β [druk].

### 4.3. ZAM-2 (W2 134–135; C1 62–63 z notatek)

```
GDY A>B : α, INACZEJ β
GDY A = B : α, INACZEJ β
```

- „Gdy podana nierówność jest spełniona, rozkaz powoduje przejście do rozkazu o numerze α; w przeciwnym przypadku do rozkazu o numerze β.” `NASTEPNY` zastępuje α lub β [W2 134–135] [pewne].
- „Wartości A i B mogą mieć ten sam lub różny charakter, tzn. jedno z nich może mieć wartość całkowitą, zaś drugie ułamkową. Wartość wyrażenia A−B nie może przekraczać przyjętej skali obliczeń.” [W2 134] [pewne]. W ZAM-41 tego ograniczenia nie ma (słowo 24-bitowe zmiennoprzecinkowe); dla ZAM-2 jest on konieczny (stałoprzecinkowe ze skalą).
- Przykłady W2 134: `GDY A×X + B>0 : 1A, INACZEJ 4B`, `GDY 0>X : 81, INACZEJ NASTĘPNY`, `GDY B (I,J)>C (I) : INACZEJ NASTĘPNY 2` (trzeci wiersz w druku **bez** `α`, z odręczną wstawką „∧ 2” [W2 134]; C1 w notatkach podaje `GDY B(I, J) > C(I) : NASTEPNY, INACZEJ 2` [C1 62 (notatki)] — wersja z notatek jest kompletną postacią [wniosek]); `GDY A = Bl[?] : 5, INACZEJ 2`, `GDY ALFA (I, K + 4) = 0 : NASTĘPNY, INACZEJ 4C`.
- Brak `<`, `≥` [C1 (notatki)] i w gramatyce W2 191: relacja jest zapisana jako glif oznaczony `[?]` („≥ [?]”); tekst rozkazów zna tylko `>` i `=` [W2 134–135; C1 notatki].
- Postać w kodzie dalekopisu: `>` w Ferrantim odpowiada `]` w M2 [JL rozpoznanie, strona z rękopisem PDF 70]; patrz rozdz. 02.

### 4.4. M22

W M22 `GDY` ma inną budowę: `GDY a:b SKOCZ DO m:n:p`, trójdrożne, gdzie `m` = a<b, `n` = a=b, `p` = a>b, a `0` zamiast etykiety znaczy „następny rozkaz”; np. `GDY DELTA:0 SKOCZ DO UJEMNA:ZEROWA:DODATNIA`, `GDY M:100. SKOCZ DO LICZ:0:0` [M22 24–25, 26] [pewne]. Nie ma `INACZEJ`.

---

## 5. SKOCZ WEDLUG

**Postać ogólna (G 89):**

```
SKOCZ WEDLUG a : e0, e1,...,en

gdzie: a jest wyrażeniem arytmetycznym całkowitym,
       e0, e1,...,en jest listą etykiet rozdzielonych przecinkami.
Listę etykiet można przenosić.
```

**Semantyka:** „Przyporządkujmy kolejnym etykietom na liście etykiet kolejne numery, poczynając od zera. Jeżeli teraz, wartością wyrażenia arytmetycznego a jest liczba całkowita i to, wynik wykonania zdania `SKOCZ WEDLUG a : e0, e1,...,ei,...,en` będzie równoważny wykonaniu zdania `SKOCZ DO ei`.” [G 89] [pewne] — **numeracja od 0**, potwierdzona przykładem [G 218] i JL 90–91 („I liczone od zera”).

„Wyrażenie arytmetyczne całkowite a musi mieć wartość nie mniejszą od zera i nie większą od ilości etykiet na liście, w przeciwnym przypadku wynik wykonania tego zdania jest nieokreślony.” [G 89] To zdanie nie jest zgodne z numeracją od 0 (lista `e0…en` ma `n+1` pozycji, a „nie większą od ilości etykiet” dopuszcza `a = n+1`), co jest prawdopodobnie nieścisłością druku [sprzeczność wewnętrzna G 89; dla implementacji patrz P4]. Poprawny zakres wg numeracji: `0 ≤ a ≤ n`.

**Przykład z G 89** (dosłownie, z przeniesieniem `,-`):

```
         ---------        (dla I=1 lub dla I=6 jako następne po SKOCZ WEDLUG wykona się zdanie 1A)
1A)      ---------
         ---------
         ---------
SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1,2A7,-
                   NASTEPNY, 1A
2)       ---------        (dla I=2 lub I=5 wykona się zdanie 2 tj. następne)
2A7)     ---------
1)       ---------
```

Tabela rozstrzygająca: lista `0:1A, 1:NASTEPNY, 2:1, 3:2A7, 4:NASTEPNY, 5:1A`; `I-1 = 0` lub `5` → `1A` (I=1 lub I=6); `I-1 = 1` lub `4` → `NASTEPNY` = zdanie `2)` (I=2 lub I=5); `I=3` → `1`; `I=4` → `2A7`. `NASTEPNY` oznacza zdanie bezpośrednio po zdaniu `SKOCZ WEDLUG` (tu: pierwsze zdanie po dwuwierszowym zapisie).

**Przykład z G 218** (w drugim rozdziale):

```
CALKOWITE : I
BLOK (0) : I
SKOCZ WEDLUG I : 1A, 1C, 1D
...
```

przy `I = 2` (wartość odziedziczona z rozdziału 0) „wykona się zdanie poprzedzone etykietą 1D” — trzecia pozycja listy.

**JL 90–91** [pewne]: `I` „zmienna lub wyrażenie arytmetyczne o wartości całkowitej dodatniej” (w praktyce nieujemnej); `I = 0` → numer pierwszy na liście; `I = 2` przy `10,13,21` → `21`; ostrzeżenie „liczymy rozkazy na liście od zera”. Dodatkowo: „Każdy numer etykiety na liście można zastąpić słowem NASTEPNY”.

**ZAM-2** [W2 124–125, 191; C1 57–58 (notatki)]:

```
SKOCZ WEDŁUG I : α, β, ..., ω
SKOCZ WEDŁUG ALFA : 1, 2A, NASTEPNY
SKOCZ WEDŁUG K2 : 3AB, 4, 2, 5C
```

„Jeśli zmienna I posiada wartość 0, rozkaz SKOCZ WEDŁUG I spowoduje przejście do rozkazu o numerze pierwszym na liście; gdy wartością I jest 2, wówczas jest wykonane przejście do rozkazu o numerze trzecim na liście itd.” [W2 125] [pewne]. `I` to **zmienna całkowita** (ZAM-41: dowolne wyrażenie całkowite). „Przed wykonaniem rozkazu SKOCZ WEDLUG I wartość zmiennej I powinna być przez program określona.” Gramatyka W2 191: lista etykiet z separatorem `, [- (KL)]` (przeniesienie przez `-` na końcu wiersza) [pewne]; W2 152 w przykładzie bębna pokazuje to samo `,-` [wniosek].

W G Dodatek D podano `SKOCZ WEDLUG I : 1E,2E,...` (str. 77) — „1E,2E,... - etykiety lub słowo NASTEPNY” [G 329].

---

## 6. POWTORZ

### 6.1. Postać ogólna i składnia

**ZAM-41 (ramka G 90):**

```
POWTORZ [OD e1] : i = j (k) l

gdzie : e1 jest etykietą,
        i jest zmienną prostą tzw. kontrolującą,
        j jest zmienną prostą albo liczbą bez znaku lub ze znakiem
          i nazywa się wartością początkową,
        k jest wyrażeniem arytmetycznym i nazywa się krokiem powtarzania,
        l jest wyrażeniem arytmetycznym i nazywa się granicą powtarzania.
Zwrot: OD e1 można pominąć gdyż nie ma wpływu na treść zdania.
```

**ZAM-2 (ramka W2 125, gramatyka W2 194, def. 24–25):**

```
POWTORZ OD α : I = J(K)L
I - zmienna prosta, J, K, L - liczby lub zmienne proste.
```

Gramatyka W2 194 (def. 24–25): `rozkaz powtórz ::= POWTÓRZ [OD numer] : nazwa = lista powtórz`, a `lista powtórz ::= { całkowita | nazwa | ułamkowa } ( { [-]całkowita | nazwa | [-]ułamkowa } ) { całkowita | nazwa | ułamkowa }`, czyli **wartość początkowa i granica są liczbami bez znaku lub zmiennymi prostymi, krok może mieć znak „-”** [pewne]. „Słowa „OD α” nie posiadają istotnego znaczenia i mogą być opuszczone. Stosowanie ich jednak czyni program bardziej czytelnym.” [W2 127].

**Różnice ZAM-41 ↔ ZAM-2 w składni parametrów:**

| | ZAM-41 | ZAM-2 |
|---|---|---|
| `i` | zmienna prosta | zmienna prosta |
| `j` | zmienna prosta lub liczba z opcjonalnym znakiem (`Z = -3.` poprawne; `A = - B` błędne) | liczba bez znaku lub zmienna prosta |
| `k` | **wyrażenie arytmetyczne** (przykład: `(A1 ◊ (7 - B))`, `(SIN (X))`) | liczba ze znakiem opcjonalnym lub zmienna prosta |
| `l` | **wyrażenie arytmetyczne** (przykład: `C + 1`, `7`, `J`, `I`, `0.`) | liczba bez znaku lub zmienna prosta |
| typ | wszystkie `i, j, k, l` całkowite albo wszystkie ułamkowe (G 93; błąd translacji 31) | „jednakowy charakter” (W2 127) |

[G 90, 93, 97, 98; W2 125–127, 194] [pewne]. Kolejne przykłady z druków zob. § 6.7 i § 12.

Nawiasy wokół kroku są częścią składni: `POWTORZ : I = 0 (1) 4`, `POWTORZ : I = N(- 1)0` [G 305 Dodatek B]; spacje nie są istotne. Przykłady z różnymi postaciami `k` i `l`: `POWTORZ OD 1 : A = 0.1 (A1 ◊ (7 - B)) C + 1` (G 97; „i j k l”: `A`, `0.1`, `(A1 ◊ (7 - B))`, `C + 1`).

Przykłady poprawne w ZAM-2 [W2 125; C1 58 notatki]: `POWTORZ OD 3 : ALFA = 0(1)29`, `POWTORZ OD 1 ERF : C3 = 0.01(0.01)1`, `POWTORZ : AB1 = XO (DELTA) 5`. (W `0.01(0.01)1` ostatnie `1` jest bez kropki w W2 125 i z kropką `1.` w notatkach C1; typ ułamkowy oczekuje `1.` — prawdopodobna nieścisłość druku, patrz P7.)

### 6.2. Wskaźnik zasięgu powtarzania (gwiazdki)

**ZAM-41 [G 90–92]**

> „Z każdym zdaniem POWTORZ związany jest tzw. wskaźnik zasięgu powtarzania, który składa się z dwóch znaków tj. gwiazdki i nawiasu zamykającego (*); musi on wystąpić w programie wcześniej (w sensie statycznym) niż związane z nim zdanie POWTORZ.”
> „Wskaźnik zasięgu powtarzania i zdanie POWTORZ stanowią pewien rodzaj nawiasów, obejmujących ciąg zdań podlegających powtarzaniu. Ciąg zdań zawarty między zdaniem POWTORZ i odpowiadającym mu wskaźnikiem zasięgu powtarzania, będziemy nazywać zasięgiem powtarzania. W szczególnym przypadku w zasięgu powtarzania może znaleźć się inne zdanie POWTORZ wraz ze swym wskaźnikiem zasięgu i zasięgiem powtarzania w tym przypadku będziemy mówić, że zasięgi zawierają się.”
> „Wskaźnik zasięgu powtarzania (lub ciąg wskaźników) może być napisany w oddzielnym wierszu lub też w tym samym wierszu co zdanie. Jeżeli wskaźnik (lub ciąg wskaźników) występuje (występują) w tym samym wierszu co zdanie języka to musi (muszą) występować z lewej strony zdania.”
> „Dodatkowo wprowadzony został skrócony zapis ciągu wskaźników i wtedy wystarczy po ciągu gwiazdek postawić jeden nawias zamykający. Np. zamiast pisać `*) *) *)` można napisać `* * *)`. Ponadto, jeżeli ciąg wskaźników powinien wystąpić po etykiecie, można go zastąpić ciągiem gwiazdek przed etykietą i wszystkie nawiasy związane ze wskaźnikiem pominąć. Np. zapis `* * 1A)` jest równoważny jednemu z poniższych zapisów: `1A)* *` lub `1A)*)*)`.”

Reguły wynikające [pewne, G 90–92, 94, 95, 98]:

1. Wskaźnik to `*)`. Jest to **element składni oznaczający miejsce początku zasięgu**, a w semantyce (G 93) zastępuje go zdanie `i = j`, czyli inicjuje zmienną sterującą. Zdanie `*)` nie jest wykonywalne samo, ale ma efekt `i = j` (G 96: „zapis `*4)` jest równoważny zapisowi `4) I = 0`” oraz „`*)` jest równoważny zdaniu `I = 0`”).
2. Wskaźnik stoi **przed** (statycznie wcześniej niż) zdaniem `POWTORZ`.
3. Wskaźniki tworzą nawiasowanie: każdy `POWTORZ` odpowiada **najbliższemu poprzedzającemu niesparowanemu wskaźnikowi** (stos). Dowód w G 92: schemat błędny z `*1)` / `*2)` / `POWTORZ OD 1` / `POWTORZ OD 2` — zasięgi powstają „podane linią ciągłą, a nie tak jak sugerowałyby odpowiednie etykiety”: „Parametry 1 i 2 w zdaniach POWTORZ są nieistotne”. Czyli `OD e1` nigdy nie wpływa na parowanie, parowanie jest wyłącznie pozycyjne.
4. Zasięgi: **rozłączne** (`*) … POWTORZ … *) … POWTORZ`), **zawierające się** (`*) … *) … POWTORZ … POWTORZ`: wewnętrzny jest pierwszy napisany `POWTORZ`) lub **ze wspólnym początkiem** (`* *)` — dwa wskaźniki przy jednym zdaniu) albo **wspólnym końcem** (dwa `POWTORZ` pod rząd). Nie ma zasięgów przecinających się (przy parowaniu stosowym nie da się ich zapisać).
5. Liczba gwiazdek musi równać się liczbie `POWTORZ`. Błędy translacji: 10 „Translator natrafił na zdanie POWTORZ dla którego nie wystąpiła gwiazdka”; 26 „Wystąpiło w programie więcej gwiazdek niż odpowiadających im rozkazów POWTORZ” [G 378–379]. SB: te same numery 10 i 26 [SB 96–97 (§ 31)].
6. Wskaźnik może być z lewej strony zdania w tym samym wierszu: `*)A (I) = 0`, `* *) S=S+A(I,J)`.
7. Wskaźnik **po etykiecie** (`3)*)`) oznacza: skok do etykiety 3 wykonuje inicjalizację `i = j`; wskaźnik **przed etykietą** (`*) 3)`) oznacza, że inicjalizacja następuje przed etykietą i skok do 3 ją omija. Skrót `* 3)` (gwiazdka przed etykietą bez nawiasu) ≡ `3)*)` [G 91, 95].

**Schematy z G 91–92 (przepisane tekstowo; strzałki z rysunków opisane):**

```
Poprawne:
1)  -------                2)  -------                3)  --------
    -------                *)  -------                    --------
*)  -------                    -------                * *) --------
    -------                *)  -------                    --------
    -------                    -------                POWTORZ:      ...
    -------                    -------                    --------
POWTORZ : I = J (K) L      POWTORZ: ...               POWTORZ:      ...
    -------                    -------
    -------                POWTORZ: ...               (wspólny początek)
                               -------
                           (zawierające się: pierwszy POWTORZ zamyka
                            drugi (wewnętrzny) *), drugi POWTORZ zamyka pierwszy *) )

4)  -------   (rozłączne zasięgi powtarzania)
*)  -------
    POWTORZ:  ....
*)  -------
    POWTORZ:  ....

Błędne:
1)  --------
    POWTORZ DO 1A : ...
    --------
* 1A) --------          (wskaźnik zasięgu winien występować wcześniej niż odpowiednie zdanie POWTORZ)

2)  *1)  -------
    *2)  -------
         POWTORZ OD 1 : ...       (G klasyfikuje jako błędne, bo etykiety OD sugerują zasięgi przecinające się; translator paruje pozycyjnie i dostaje zasięgi nawiasowane
         POWTORZ OD 2 : ...        pozycyjnie, a nie „według etykiet”, G 92)
```

(W G 91 zasięg 2) schematu poprawnego ma dwa `*)` w pierwszym i trzecim wierszu grupy; wewnętrzny zasięg obejmuje wiersze między drugim `*)` a pierwszym `POWTORZ`; zewnętrzny kończy drugi `POWTORZ`.)

Przykład z błędnym zagnieżdżeniem etykiet `OD` (G 98): `*1)` `*2)` … `2A) POWTORZ OD 2 : A = 0. (1.) 3.` / `1A) POWTORZ OD 1 : A = 0. (2.) 10.` — „Przy zawierających się zasięgach, zmienne kontrolujące powinny być różne; w tym przypadku proces powtarzania nigdy się nie skończy”.

**ZAM-2 [W2 127–133; W2 194, def. 22–23]**

> „Stosując rozkaz POWTÓRZ OD α stawiamy znak * z lewej strony numeru α; jeśli stosujemy rozkaz POWTÓRZ od rozkazu nie zaopatrzonego w numer, wówczas stawiamy przy rozkazie tym znaki *” [W2 127–128] (schematy: `* 6)` ↔ `POWTÓRZ OD 6: . . .`; `*)` ↔ `POWTÓRZ: . . .`).
> „Jeżeli do jednego rozkazu odnosi się kilka rozkazów POWTÓRZ, to przed tym rozkazem stawiamy tyle znaków *, ile jest tych rozkazów” (`*** 5C)` i trzy `POWTÓRZ OD 5C: …`) [W2 128].
> „Rozkaz POWTÓRZ może się odnosić tylko do rozkazu, wypisanego przed nim w programie.” [W2 129]
> „Dwa zasięgi mogą być albo całkowicie rozłączne /tzn. nie posiadać żadnego wspólnego rozkazu/, albo jeden z nich może zawierać się wewnątrz drugiego.” Niedozwolone: `* 51)`, `* 44)`, `POWTÓRZ OD 51:…`, `POWTÓRZ OD 44:…` — „pętle nie mogą się przecinać” [W2 129–130; w notatkach C1 numery `31`, `44`, `51`, `34` odczytane z trudem].
> Gramatyka [W2 194]: `zasięg powtórz ::= { zdanie powtórz | [numer]) } ciąg zdań`; `zdanie powtórz ::= * zasięg powtórz rozkaz powtórz`. Czyli zasięg = gwiazdka, (zagnieżdżony zasięg lub `[numer])`), ciąg zdań, `POWTÓRZ` — składnia jest **rekurencyjnie nawiasowa**, zgodnie z parowaniem stosowym [pewne].

Zasady parowania w ZAM-2 [wniosek]: gramatyka W2 194 jest czysto nawiasowa, więc `* 51) * 44) POWTÓRZ OD 51 POWTÓRZ OD 44` jako ciąg znaków można sparsować jako dwa zagnieżdżone zasięgi (jak w G 92), a tekst W2 nazywa go błędnym tylko dlatego, że `OD α` „sugerowałoby” zasięgi przecinające się. Dlatego nie wiadomo, czy translator ZAM-2 sprawdzał zgodność `OD α` z gwiazdką (P5).

Reguła 6 W2 (skoki do wnętrza zasięgu) opisana w § 6.5.

**SB [SB 49–50, 59–63]:** „Rozkaz POWTORZ każe wykonywać działania począwszy od miejsca zaznaczonego w programie gwiazdką.” Przykłady z gwiazdkami: `*)Y = PWK(1 - X◊X)`; `**) S = S + A(I,J)` z uwagą „rozkaz `**) S = S + A (I,J)` jest opatrzony dwiema gwiazdkami, ponieważ do niego odnoszą się dwa rozkazy POWTORZ” (w druku programu `* *) S=S+A(I,J)`). SB rysuje trzy układy: prawidłowe zagnieżdżone (`*) … *) … POWTORZ … POWTORZ`), rozłączne i błędne przecinające się [SB 61–62].

**JL [JL 88–89]:** „rozpoczęcie pętli sygnalizowane jest gwiazdką stojącą przed jej pierwszym rozkazem”, „pętle nie mogą się przecinać, tzn. że ich zakresy nie mogą się zazębiać”; „Pętlę można również zapisać … `*) A (I) = B (I) + 2` / `POWTORZ : I = 0 (1) N` tzn. bez numeru etykiety”. W druku JL gwiazdka bywa drukowana jako `*` lub `?` (np. `?1)GDY KLUCZ NRST:7,INACZEJ 6` w programie TM, JL 63).

**M22 (różnica):** zamiast gwiazdek para `DLA zmienna=pocz:krok:koniec` … `POWTORZ zmienna`; „cykl może wchodzić kolejno w skład co najwyżej dziewięciu cykli”, cykle „mogą się obejmować lub występować jedna za drugą, nie mogą natomiast przecinać się”; „nie można „wchodzić” do wnętrza cyklu z zewnątrz”; **niedozwolone są również wyjścia z cyklu przed wykonaniem wszystkich działań** [M22 26–27, 37–38] [pewne]. Wartości `pocz`, `krok`, `koniec` mogą być wyrażeniami, które „nie mogą ulegać zmianie w trakcie wykonywania rozkazu DLA”.

### 6.3. Semantyka: definicja przez rozwinięcie

**Całkowite POWTORZ (G 93)** — dosłownie:

> „Zdanie POWTORZ OD e1 : i = j (k) l powoduje wielokrotne wykonanie co najmniej jednokrotne odcinka programu zwanego zasięgiem powtarzania. Pierwszy raz dany odcinek programu wykonuje się dla wartości i = j, każde następne wykonanie zasięgu odbywa się dla wartości i zwiększonej o wartość wyrażenia k. Gdy wartość zmiennej i „osiągnie” wartość wyrażenia l, to proces powtarzania będzie przerwany i przechodzi się do wykonania zdania napisanego bezpośrednio po POWTORZ.”
> „W zdaniu POWTORZ wszystkie wielkości: i, j, k, l muszą być jednocześnie całkowite lub jednocześnie ułamkowe. W pierwszym przypadku będziemy mówili, że POWTORZ jest całkowite a w drugim, że ułamkowe.”

Odcinek

```
*) -------
   -------      (zasięg powtarzania)
   -------
POWTORZ : i = j (k) l
   -------
```

jest równoważny:

```
          -------
          i = j                 (zamiast wskaźnika zasięgu powtarzania)
      e1) -------
          -------               zasięg powtarzania
          -------
          GDY i = l : e2, INACZEJ NASTEPNY   (zamiast POWTORZ)
          i = i + k
          SKOCZ do e1
      e2) -------
```

gdzie `e1` i `e2` „są unikalnymi etykietami w całym programie wygenerowanymi przez translator i niemożliwymi do napisania przez programistę”.

**Ułamkowe POWTORZ (G 96):**

```
   ---------
   i = j
e1) -------
   -------
   GDY ABS (k/2) > ABS (i-l) : e2, INACZEJ NASTEPNY
       i = k + i
       SKOCZ DO e1
e2) --------
```

> „Warunek w zdaniu GDY w powyższej definicji został wprowadzony, albowiem liczby ułamkowe w pamięci maszyny są obarczone pewnym błędem związanym z ich reprezentacją binarną i warunek użyty przy definicji całkowitego POWTORZ w ogólnym przypadku jest niemożliwy do spełnienia. Użyty zwrot „osiągnie” — w ogólnym opisie zdania POWTORZ — oznacza równość w przypadku całkowitych parametrów i spełnienie warunku wyżej omawianego w przypadku parametrów ułamkowych.”
> „proces powtarzania dla parametrów ułamkowych będzie zakończony wtedy, gdy bezwzględna wartość różnicy wartości zmiennej kontrolującej i granicy powtarzania będzie mniejsza od bezwzględnej wartości połowy kroku powtarzania.” [G 97]

**ZAM-2 [W2 125–127]** daje dokładnie te same rozwinięcia, z innymi nazwami (`n1`, `n2`):

```
I = J
n1) ... zasięg
GDY I = L : n2, INACZEJ NASTEPNY
I = I + K
SKOCZ DO n1
n2) ...
```

i dla ułamkowych `GDY ABS (K/2)>ABS (I - L) : n2, INACZEJ NASTĘPNY` / `I = I + K` / `SKOCZ DO n1`. Komentarz: „aktualna wartość I jest najbliższa wartości L spośród wszystkich możliwych wartości I” [W2 127]. Reguła 7 [W2 133]: gdy `J, K, L` ułamkowe i zaokrąglone tak, że `I` nie może zrównać się z `L`, „zakończenie powtarzania następuje dla wartości I najbliżej wartości L”.
SB/JL streszczają to samo bez wzorów, JL dodaje przykład opisu (suma A(0)+A(1)+A(2) = 15+35+62 = 112, JL 88).
M22: „Powtarzanie skończy się, gdy wartość M będzie różniła się od 99 mniej niż o pół kroku równego 2” [M22 26].

### 6.4. Wnioski z definicji (kiedy sprawdzany warunek; ile razy ciało; zmienna po zakończeniu)

Wnioski G 94 (dla całkowitego), potwierdzone G 97 dla ułamkowego (wnioski 1, 2, 4, 5):

1. „Zasięg powtarzania musi być wykonywany przynajmniej raz.”
2. „Niezależnie od kroku powtarzania, jeżeli wartość początkowa jest równa wartości końcowej, to zasięg powtarzania wykonywany będzie tylko raz.”
3. „Jeżeli wartość zmiennej kontrolującej nie osiągnie dokładnie wartości granicy powtarzania, to zasięg powtarzania może wykonywać się bez końca.”
4. „Wykonywanie zdań z zasięgu powtarzania bez nadania wartości początkowej dla zmiennej kontrolującej jest niedozwolone (np. wykonanie zdania SKOCZ do wnętrza zasięgu powtarzania).”
5. „W przypadku zawierających się zasięgów powtarzania zmienne kontrolujące nie mogą być identyczne.”

Z rozwinięcia wynikają jednoznacznie [pewne dla ZAM-41 i ZAM-2, o ile reguły dosłowne, bo definicje są jednakowe; konkretne sformułowania w nawiasach to [wniosek]]:

| Pytanie | Odpowiedź |
|---|---|
| Kiedy sprawdzany warunek? | **Po** wykonaniu ciała (test na końcu). Najpierw `i = j`, ciało, potem `GDY i = l`, w razie braku `i = i + k` i powrót. |
| Czy ciało wykonuje się co najmniej raz? | Tak [G 94, wniosek 1]. |
| Co przy `j = l`? | Ciało raz; potem wyjście, niezależnie od `k` [G 94, wniosek 2]. |
| Wartość `i` po zakończeniu (całkowite) | Wartość `l` (ostatni przebieg miał `i = l`; krok nie był dodany). [wniosek z G 93]; ZAM-2 jawnie: „ostatnia z przyjętych wartości I zostaje zachowana w dalszym ciągu programu” zarówno po przerwaniu (skok na zewnątrz), jak po wykonaniu [W2 131] [pewne]. |
| Wartość `i` po zakończeniu (ułamkowe) | Ostatnia wartość użyta w ciele, najbliższa `l`, **niekoniecznie równa `l`** (np. `0. (0.3) 1.`: wartości 0., 0.3, 0.6, 0.9; przy `i`=0.9 jest `|0.15| > |0.9-1.|`, więc koniec z `i`=0.9) [wniosek z G 96]. |
| Krok ujemny | Dozwolony: `POWTORZ : I = 4 (-1) 0`, `Z = -3. (1.) 0.`, `L = 0. (-1.) 2.` [G 97, 100, 305]. Test jest `i = l` (całkowite) lub `|k/2| > |i - l|` (ułamkowe), więc kierunek nie jest sprawdzany. Jeśli krok ma „zły” znak, pętla nie kończy się (G 94 wniosek 3; G 97 przykład 3 `L = 0. (-1.) 2.`: „Mimo, że granica powtarzania nigdy nie zostanie osiągnięta, to proces powtarzania może być przerwany gdy będzie spełniona relacja A > B”). |
| Krok zero | Pętla nieskończona (o ile `j ≠ l`) [wniosek]. |
| Typ zmiennej sterującej | Całkowita (zadeklarowana w `CALKOWITE`) lub ułamkowa; `j, k, l` tego samego typu (błąd translacji 31 „Wszystkie parametry POWTORZ powinny być tego samego typu”, SB: „niejednolite”) [G 93, 379; SB 96–97]. SB: „rozkaz ten musi być poprzedzony rozkazem CALKOWITE:I” [SB 92]. |
| Kiedy obliczane `k`, `l`? | Wg rozwinięcia G `l` i `k` są obliczane **przy każdym** teście i kroku (`GDY i = l`, `i = i + k`). SB: „wartości A,B,C muszą być obliczone przed wejściem do pętli” [SB 92]; M22: wartości nie mogą się zmieniać w trakcie cyklu [M22 27]. Zmiana `k` lub `l` w ciele nie jest w ZAM-41 zabroniona wprost, ale źródła ostrzegają [wniosek]. |
| Co gdy `j` wymaga obliczenia? | `j` to zmienna prosta lub liczba — nie wyrażenie; `i = j` wykonywane raz przy wejściu przez `*)`. |

Przykład z równoważnością G 94 (wyzerowanie bloku, równoważny kod z `GDY I = 4`, § 4.1):

```
CALKOWITE : I
BLOK (4) : A
*)A (I) = 0
POWTORZ : I = 0 (1) 4
```

### 6.5. Skoki do wnętrza zasięgu i wyjścia z zasięgu

**ZAM-41 [G 94–98]**

- Wyjście skokiem poza zasięg przed zakończeniem jest dozwolone (G 97: „proces powtarzania może być przerwany gdy będzie spełniona relacja A > B”; SB 63: „Dozwolone są wyskoki z pętli przed zakończeniem wszystkich obliczeń”).
- Skok do wnętrza zasięgu z zewnątrz jest zabroniony: „Nie wolno natomiast zarządzać skoku do pętli z zewnątrz” [SB 63]; G 94 wniosek 4; G 95 przykład błędny 2:

```
2)  CALKOWITE : I
    BLOK (4) : H
    SKOCZ DO 3
    --------
 *) 3) A(I) = 0
    POWTORZ : I = 0 (1) 4
```

„Zapis `*)` jest równoważny zdaniu `I = 0`, stąd `SKOCZ DO 3` omija nadanie wartości początkowej dla I. Ale mielibyśmy poprawny program gdyby zamiast `*) 3)` było napisane `* 3)` co jest równoważne zapisowi `3)*)`.”

- Przykład błędny 3 (G 95–96) — nieskończona pętla:

```
3)  ---------
    CALKOWITE : I
 *4) GDY I = 2 : 5A, INACZEJ 6
    5A) I = I + 1
    SKOCZ DO 4
 6) POWTORZ OD 4 : I = 0 (1) 4
    ---------
```

„Odcinek programu będzie wykonywał się bez końca, gdyż przy I = 2 wykona się zdanie 5A a następnie SKOCZ DO 4, które spowoduje wykonanie operacji I = 0 (zapis `*4)` jest równoważny zapisowi `4) I = 0`).” (Etykieta `6)` stoi na zdaniu `POWTORZ` — etykieta na zdaniu `POWTORZ` jest dozwolona i oznacza miejsce testu `GDY i = l`, patrz SB 70 i § 12.)

- Przykład błędny z wejściem po wskaźniku (G 98): `SKOCZ DO 1A` / `*)---------` / `1A) POWTORZ : A = B (C) D` — „wejście do wnętrza zakresu powtarzania, A nie posiada wartości początkowej”.
- Błędne parametry (G 98): `*)---` / `POWTORZ : A = - B (C) + 1` — „Wartością początkową nie może być zmienna ze znakiem oraz + 1 jest całkowite”.

**ZAM-2 [W2 130–132]** — reguły 4–6:

4. Przerwanie: „w zasięgu rozkazu POWTÓRZ może znajdować się rozkaz sterujący, który spowoduje przejście do wykonania rozkazu, położonego poza zasięgiem POWTÓRZ. Mówimy wówczas, że działanie POWTÓRZ zostało przerwane”. Zakończenie przez zrównanie `I` z `L`: „zostało wykonane”.
5. Ostatnia wartość `I` zachowana po przerwaniu i po wykonaniu. „Umożliwia to również chwilowe przerwanie działania POWTÓRZ w celu wykonania pewnego odcinka programu, a następnie powrót do zakresu danego POWTÓRZ; ten odcinek programu może korzystać z aktualnej wartości I, lecz nie może zmieniać jej wartości” (schemat `SKOCZ DO 2` … `SKOCZ DO 3`).
6. „Przejście skokiem do wykonania rozkazu znajdującego się w zasięgu pewnego rozkazu POWTORZ jest możliwe ponadto w następujących przypadkach: gdy wykonywanym rozkazem jest rozkaz o numerze α i rozkaz POWTÓRZ ma formę POWTÓRZ OD α; gdy przejście odbywa się na skutek wykonania rozkazu sterującego, znajdującego się w zasięgu tego samego rozkazu POWTÓRZ. Poza opisanymi wyżej przypadkami, żadne przejście do wykonania rozkazu z zasięgu POWTÓRZ nie jest dopuszczalne.” Niedozwolone przykłady: skok z góry do wnętrza, skok z dołu do wnętrza i skok na wiersz samego `POWTÓRZ OD 3GX` z dołu (schemat `* 3GX` / `POWTÓRZ OD 3GX:...`; trzy skoki).

Ciekawe różnice (ZAM-41 ↔ ZAM-2): w ZAM-2 reguła 6a wprost dopuszcza wejście pod etykietę `α`, która niesie gwiazdkę i jest początkiem zasięgu (bo gwiazdka stoi „z lewej strony numeru”, czyli przed etykietą, i skok do α powoduje wykonanie inicjalizacji — zgodnie z rozumieniem G `* 3) ≡ 3)*)`). ZAM-41 formuje to inaczej: bez rozróżnienia „OD α”, tylko położeniem `*)` względem etykiety. Reguła 6b (skok z wnętrza tego samego zasięgu) odpowiada G, gdzie wyskoki i skoki wewnątrz zasięgu są naturalnie dozwolone (SB 70: `SKOCZ DO 2` do zdania `POWTORZ` z wnętrza zasięgu).

**SB:** „Nie wolno natomiast zarządzać skoku do pętli z zewnątrz. Np. zły jest następujący program: `*4)` / `5)` / `POWTORZ OD 4 : ...` / `SKOCZ DO 5`” [SB 63].

**M22:** w ogóle nie wolno wychodzić z cyklu przed końcem (przykład z `GDY X:DOKLADNOSC SKOCZ DO ET:0:0` wewnątrz `DLA I … POWTORZ I` oznaczony „Źle”) [M22 37–38].

### 6.6. Zagnieżdżanie, zmienne sterujące, zasięgi wspólne

- Zasięgi mogą się zawierać do dowolnej głębokości (G; w M22 do dziewięciu). Zmienne sterujące zasięgów zawierających się muszą być **różne** [G 94 wniosek 5, 98] — inaczej „proces powtarzania nigdy się nie skończy” (przykład G 98: `A` w obu `POWTORZ`).
- Ciąg wskaźników i ciąg `POWTORZ` odpowiadają sobie symetrycznie (pierwszy napisany `POWTORZ` ↔ najbardziej wewnętrzny, czyli ostatni wskaźnik). Przy wspólnym początku (`* *) S = S + A(I,J)` wg SB) powstają dwie inicjalizacje `i = j` wykonywane przy każdym wejściu w tym miejscu; ich kolejność G nie podaje [P6]. Nie ma ona znaczenia przy niezależnych `j` (`J=0(1)3`, `I=0(1)2`) ani gdy zależność dotyczy tylko granicy, np. `POWTORZ : J = 0 (1) I` (G 94, przykład macierzowy: `I` wchodzi do `l`, nie do `j`).
- Wspólny koniec (`POWTORZ` pod rząd): zewnętrzny `POWTORZ` wykonuje się po zakończeniu wewnętrznego; wewnętrzny jest pierwszym w tekście [G 92 schemat 2, 3; SB 60 `POWTORZ : J=0(1)3` / `POWTORZ : I=0(1)2` — `J` zmienia się najszybciej].
- Etykieta na zdaniu `POWTORZ`: skok na nią wykonuje test z rozwinięcia (`GDY i = l`), zob. § 12 (SILNIA, W2 przykład 7).

### 6.7. Przykłady z G (z wyjaśnieniami)

Przykład macierzowy (G 94) — zapis dosłowny z druku (gwiazdek `*)` w druku **brak**, patrz uwaga):

```
CALKOWITE : I, J, K, N, M
BLOK (3,3) : A,B
--------
--------      (zakładamy, że elementy bloku B posiadają wartości)
--------
 S = 0
 S = S + B (I,K) ◊ B (J,K)
 POWTORZ : K=0 (1) 3
 A (I,J) = S
 A (J,I) = S
 POWTORZ : J = 0 (1) I     (zmiana wartości J i I)
 POWTORZ : I = 0 (1) 3
---------
```

Objaśnienie z druku (po prawej): `S = suma po k=0..3 b_ik × b_jk` dla ustalonych `i,j`; `a_ij = S`; `a_ji = S`; wynik `a_ij = sum_{k=0..3} b_ik × b_jk` [G 94–95]. **Uwaga:** w druku (obraz p094.jpg sprawdzony) przy tym przykładzie nie ma żadnych wskaźników `*)`, więc dosłownie jest to program błędny (błąd 10). Zamierzona struktura to `*) *) S = 0` (wspólny początek dla pętli `J` i `I`; wewnętrzna `K`) i `*) S = S + …` dla `K`. Interpretacja: pętle `I = 0..3` (zewnętrzna), `J = 0..I` (środkowa), `K = 0..3` (wewnętrzna) [wniosek]. Brak gwiazdek to błąd druku G [jedno źródło, sprzeczność z regułą 5 z G 91].

Pozostałe przykłady G: `POWTORZ OD 1 : A = 0.1 (A1 ◊ (7 - B)) C + 1` (poprawny, G 97), `POWTORZ : Z = -3. (1.) 0.` (4 wykonania: -3, -2, -1, 0), `POWTORZ OD 3 : L = 0. (-1.) 2.` (poprawny składniowo, kończy się tylko przez skok), schemat G 98 (`POWTORZ OD 4 : A = C (SIN (X)) C + 7`, w którym granicą jest `C + 7`, a krokiem `(SIN (X))` — „ten odcinek programu będzie zawsze powtarzany”).

---

## 7. GDY BYL NADMIAR

**Postać ogólna (G 103):** `GDY BYL NADMIAR : e1,, INACZEJ e2` (w druku „`e1,,`” — podwójny przecinek jest prawdopodobnie błędem druku lub oznacza miejsce na spację; w Dodatku D jest `GDY BYL NADMIAR : 1E, INACZEJ 2E` [G 329] — jedna `,`) [pewne co do treści].

**Semantyka:** „Zdanie powyższe powoduje zbadanie wskaźnika nadmiaru stałoprzecinkowego i: jeżeli wskaźnik jest ustawiony w stan TAK, to ustawia się go w stan NIE i wykonywane jest przejście do zdania o etykiecie e1. Jeżeli wskaźnik nadmiaru stałoprzecinkowego jest ustawiony w stan NIE to zdanie e2 zostanie wykonane jako następne. Wskaźnik nadmiaru pozostanie nadal w stanie NIE.” „Wskaźnik nadmiaru stałoprzecinkowego przed rozpoczęciem pracy programu jest zawsze ustawiony w stan NIE… Jeżeli wskaźnik nadmiaru jest ustawiony w stan TAK, to ponowne przekroczenie zakresu nie powoduje zmiany stanu wskaźnika. Ustawienie wskaźnika w stan NIE jest możliwe tylko przy pomocy zdania GDY BYL NADMIAR.” [G 103] [pewne]. Przypadki ustawienia TAK: wyrażenie całkowite przekroczyło zakres (wynik lub pośrednie), zamiana ułamkowej na całkowitą przekroczyła zakres, niektóre funkcje (Dodatek B). Szczegóły (zakresy, stałe, `NIWELUJ NADMIARY`) w 03 § 7.

**Przykłady G 104:**

```
1) CALKOWITE: A,B,C
   GDY BYL NADMIAR: NASTEPNY, INACZEJ NASTEPNY   (powoduje ustawienie wskaźnika w stan NIE niezależnie w jakim był stanie poprzednim bez zmiany kolejności wykonywania zdań programu)
   A = B + C
   GDY BYL NADMIAR: NASTEPNY, INACZEJ 1E
   A = B/2 + C/2     (przy liczeniu wzoru: (B+C)/2 nastąpiłoby również przekroczenie zakresu)
1E) ----------

2) CALKOWITE: A,B,C
5) A = B + C
6) B = B  C   [?]
7) C = A/B + A
8) GDY BYL NADMIAR: 1, INACZEJ 3
1) ----------
3) ----------
```

„W powyższym przykładzie wystarczy aby przy wykonywaniu jednego ze zdań 5,6,7 nastąpiło przekroczenie zakresu, żeby po zdaniu 8 wykonało się bezpośrednio zdanie 1.” [G 104]

**ZAM-2 [W2 135; C1 63 notatki]:** `GDY BYŁ NADMIAR : α, INACZEJ β`; „Gdy we wskaźniku nadmiaru znajduje się liczba 1, rozkaz ten powoduje przejście do rozkazu o numerze α; w przeciwnym przypadku /gdy we wskaźniku nadmiaru znajduje się liczba 0/ do rozkazu o numerze β… Równocześnie rozkaz ten powoduje wpisanie liczby 0 do wskaźnika nadmiaru.” Nadmiar to wystąpienie liczby przekraczającej zakres przyjętej **skali** (ZAM-2 ma stały przecinek, więc wskaźnik dotyczy także ułamków; w ZAM-41 ułamki zmiennoprzecinkowe mają osobny nadmiar zmiennoprzecinkowy, który nie ustawia tego wskaźnika, 03 § 7.2) [W2 135; G 62, 103; wniosek na podstawie G 62 i 03].

SB/JL: w SB `NIWELUJ NADMIARY:TAK` jest zdaniem czołówki SAKO (nie `GDY BYL NADMIAR`); w zestawieniu SB (§ 30) `GDY BYL NADMIAR` nie występuje.

---

## 8. GDY KLUCZ

**ZAM-41 (G 105):**

```
GDY KLUCZ w : e1,, INACZEJ e2
gdzie: w jest wyrażeniem arytmetycznym całkowitym, które może przyjmować wartości od zera do 23
       e1,, e2 są to etykiety.
```

(„`e1,,`” w druku jak w `GDY BYL NADMIAR`.) „Wyrażenie arytmetyczne w wskazuje numer klucza w tzw. rejestrze kluczy, który jest badany w trakcie wykonywania zdania GDY KLUCZ. Jeżeli klucz o numerze w jest w stanie 1, to jako następne po omawianym zdaniu będzie wykonywane zdanie poprzedzone etykietą e1; w przeciwnym przypadku zostanie wykonane jako następne zdanie e2. Rejestr kluczy posiada 24 pozycje ponumerowane od 0 do 23, każda z pozycji może przyjąć stan zero lub 1.” [G 105] [pewne]. Ustawianie: zdaniem czołówki `KLUCZE [: n1,n2,...]` przed startem (liczby 0–23 = klucze w stanie 1; reszta 0; brak listy = same zera) oraz przez operatora z monitora (formuła `n - W - k - b *`, np. `0-W-17-1 *` ustawia klucz 17 w stan 1, `0-W-16-0 *` zeruje klucz 16) [G 249–250]. Zdanie `LIKWIDUJ STOP` sprawdza „rejestr kluczy zawiera same jedynki” [G 251]. JL 92: rejestr zajmuje jedno słowo krótkie (`adres PAO = 3`), „Numer pozycji słowa, w której znajduje się bit określa numer klucza”; ustawianie `0 - W - NR klucza - 1 *`, kasowanie `0 - W - Nr klucza - 0 *`; „Przerzucenie problemu automatycznie zeruje rejestr kluczy”; w JL klucz 16 to „17 pozycja” bitu (numeracja kluczy od 0) [JL 92]. Którym końcem słowa liczy się pozycję 0, źródła nie mówią (P8).

**Przykłady G 106:**

```
GDY KLUCZ 7 : 1A, INACZEJ 1B     (stan klucza numer 7 jest 1 → 1A, w przeciwnym przypadku 1B)

CALKOWITE: I
1 KLUCZ)  ----------
          GDY KLUCZ I-1 : 1KLUCZ, INACZEJ 2KLUCZ
          ...
2 KLUCZ)  ----------
```

Użycie z zasięgiem: JL 63 (program TM w SAS): `?1)GDY KLUCZ NRST:7,INACZEJ 6` / `6)POWTORZ OD 1:NRST=8(2)18` — numer klucza jest zmienną sterującą pętli (klucze 8, 10, …, 18). JL 92: `18) GDY KLUCZ 5 : 19; INACZEJ 22` (w druku średnik przed INACZEJ, nie przecinek [druk JL]).

**ZAM-2 [W2 136]:** `GDY KLUCZ I : α, INACZEJ β`; „Gdy klucz, wskazany przez rozkaz, jest **opuszczony** w trakcie działania maszyny, rozkaz ten powoduje przejście do rozkazu o numerze α”; `I` — zmienna prosta lub liczba całkowita 0–35; „Klucze … znajdują się na pulpicie operatora maszyny ZAM-2. Są one ponumerowane liczbami od 0 do 35. Każdy z nich ma dwa stany: podniesiony i opuszczony”. Przykłady `GDY KLUCZ 15 : 2 CD, INACZEJ 3`, `GDY KLUCZ I : NASTĘPNY, INACZEJ 5X`. Gramatyka W2 191: klucz jako `nazwa` lub `całkowita`. W2 ex 6: przy normalnej pracy klucz 1 jest **opuszczony** i program przechodzi do rozdziału 2; przy kontroli jest podniesiony [W2 64]. Wniosek ZAM-2: warunek spełniony = klucz opuszczony. [pewne].

**Różnica ZAM-41 ↔ ZAM-2:** liczba kluczy 24 (0–23) zamiast 36 (0–35) [G 326, Dodatek C d] [pewne]; klucz w ZAM-41 to bit rejestru w pamięci (stan 1), w ZAM-2 fizyczny przełącznik na pulpicie; w ZAM-41 ustawia się go zdaniem `KLUCZE` i przez monitor.

W JL `I` w `GDY KLUCZ I`: „liczba lub zmienna, lub wyrażenie arytmetyczne” [JL 91]. Przy interpreterze bez pulpitu: klucze są parametrem uruchomienia (np. lista numerów w stanie 1).

---

## 9. STOP

**ZAM-41 (G 107):**

```
STOP [:] e1
gdzie : e1 jest etykietą; znak dwukropka jest nieistotny
```

- „Zdanie to musi być ostatnim wykonywanym zdaniem programu i powoduje zakończenie pracy programu. Zdanie STOP może być używane w programie wielokrotnie.”
- „W zależności od dodatkowego życzenia, translator może tak przetłumaczyć zdanie STOP na program wynikowy, że ostateczną decyzję, czy praca programu wynikowego ma być definitywnie zakończona czy też kontynuowana, poczynając od etykiety e1, pozostawia się operatorowi. W tym przypadku następuje zawieszenie pracy programu aż do chwili interwencji operatora. To dodatkowe życzenie sygnalizowane jest przy pomocy zdania LIKWIDUJ STOP” (zdanie czołówki translatora; G 251–252). Zawieszenie jest zdejmowane z monitora formułą `n - S *` (n = priorytet 0 lub 1) albo gdy rejestr kluczy nie zawiera samych jedynek.
- „Mimo braku żądania co do zawieszenia pracy programu wynikowego, etykieta e1 w zdaniu STOP musi wystąpić (nie musi występować po lewej stronie), gdyż w opisie przyczyn zakończenia programu wykorzystuje się ją w celu poinformowania, które ze zdań STOP było wykonane w danym przypadku (patrz POST MORTEM — opis ZAKO)”. Czyli: **`STOP` bez etykiety jest błędem składni; etykietą może być `NASTEPNY`**. Etykieta w `STOP` nie musi nigdzie występować w programie jako etykieta (druk: „nie musi występować po lewej stronie”).

Przykłady G 108 (dosłownie): `STOP 1ETY` / `1ETY) …` / `STOP NASTEPNY` / `1A) …` / `STOP:1A` / `STOP 1A` / `STOP NASTEPNY`.

Zakończenie: przyczyna zakończenia „63” oznacza wykonanie `STOP` bez `POST MORTEM`; z `POST MORTEM` wypisywane jest słowo `STOP` z etykietą-parametrem i numer ostatniego rozdziału [G 287–288, przykład 3: `PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO STOP NASTEPNY … W ROZDZIALE 0 LR = 1593. POZOSTALO CZASU: 7999993.`].

SB: `STOP NASTEPNY` „rozkaz zatrzymujący maszynę i kończący wykonywanie programu” [SB 92 (§ 30), 16]. JL 92–93: „zatrzymanie się maszyny i po ponownym uruchomieniu rozpoczęcie pracy od rozkazu o numerze (etykiecie) β; względnie powoduje zawieszenie maszyny, jeżeli w czołówce SAKO występuje zdanie LIKWIDUJ STOP”; przykład `28) STOP 30` / `29) IDZ DO ROZDZIALU : 5` / `30) IDZ DO ROZDZIALU : 8`: „EMC zatrzyma się na rozkazie nr 28, a następnie wystartuje od rozkazu nr 30”.

**ZAM-2 [W2 136]:** `STOP α`; „Rozkaz powoduje zatrzymanie pracy maszyny. Po ponownym naciśnięciu przycisku START maszyna rozpoczyna pracę od rozkazu o numerze α.” `α` — numer lub `NASTĘPNY`; przykłady `STOP 10`, `STOP 1ABC`. C1: „Ostatnim wykonanym rozkazem jest rozkaz STOP, sygnalizujący zakończenie wykonywania programu i zatrzymanie się maszyny” [C1 27].

**Różnica:** w ZAM-2 `STOP α` jest fizycznym zatrzymaniem z możliwością wznowienia od `α` (przycisk START); w ZAM-41 domyślnie kończy program (wznowienie tylko po `LIKWIDUJ STOP`); w ZAM-41 etykieta jest obowiązkowa ze względu na post mortem. **`STOP` z numerem?** — w ZAM-41 etykieta jest parametrem; `STOP` bez parametru nie istnieje (ani w G, ani w SB, ani w W2). M22: `STOP` bez parametru, jako rozkaz zatrzymujący, wznawiany przyciskiem START (`LINIA 1 STOP`, `STOP SKOCZ DO ET`) [M22 15–16].

---

## 10. KONIEC

### 10.1. ZAM-41 (G 219–220)

```
KONIEC [:][n]
gdzie: n jest numerem rozdziału i może przyjmować wartości od 0 do 32000.
Dwukropek jest nieistotny.
```

> „Zdanie KONIEC spełnia dwie funkcje: 1. Wyznacza koniec programu, 2. Parametr zdania n informuje dodatkowo, który z rozdziałów w momencie startu programu wynikowego ma się wykonać jako pierwszy. Brak parametru n oznacza, że należy wykonywać program poczynając od początku pierwszego rozdziału występującego w programie.”

Przykłady z druku [G 219–220]: jednorozdziałowe `KONIEC` i `KONIEC  0` — „start nastąpi w obu przypadkach poprawnie od początku programu”; `ROZDZIAL : 2 … ROZDZIAL : 3 … KONIEC` → pierwszym wykonywanym rozdziałem jest 2; `ROZDZIAL : 2`, `ROZDZIAL : 1`, `ROZDZIAL : 3`, `KONIEC : 3` → rozdział 3.

Dodatkowe fakty:
- „Ostatnim zdaniem programu musi być zdanie KONIEC” [G 19]. Etykiet przed `KONIEC` G nie zakazuje wprost (zakaz dotyczy `ROZDZIAL` i `JEZYK SAKO`, G 43) [wniosek].
- Przed pierwszym rozdziałem brak `ROZDZIAL` jest równoważny `ROZDZIAL : 0` [G 212]; `KONIEC` jest tylko na końcu całego programu (nie przy każdym rozdziale); program wielorozdziałowy to „ciąg programów … z których każdy poprzedziliśmy zdaniem ROZDZIAL i z każdego, z wyjątkiem ostatniego, usunęliśmy zdanie KONIEC” [G 211, 213].
- Błąd 35: „Za duży parametr zdania KONIEC lub IDZ DO ROZDZIALU” [G 380].
- W czołówce translatora występuje też zdanie `KONIEC` (jedno z czterech zdań kończących czołówkę, G 234–235); to inne zdanie, nie mylić z `KONIEC` programu SAKO (rozdz. 10).
- Podprogram trwa do następnego `PODPROGRAM`, `ROZDZIAL` lub `KONIEC` [G 192]. Gdy nie ma podprogramów, program główny kończy się przed `ROZDZIAL`/`KONIEC` [G 193].

SB: program kończy się `KONIEC:O` (druk; `O` jak litera lub zero), „rozkaz kończący program, w którym nie podano nazwy rozdziału” [SB 15–16, 89]; `KONIEC:57` — „koniec programu wielorozdziałowego; nazwa rozdziału, od którego należy zacząć wykonywanie programu” (SB 89) i czytanie programu z taśmy „przerywa się w chwili, gdy maszyna przeczyta słowo KONIEC:O” [SB 15]. JL 86: „Liczba n /naturalna/ oznacza nazwę pierwszego rozdziału programu. Jeżeli program rozpoczął się od rozdziału zero /ROZDZIAL : 0/ wówczas na końcu programu umieszczamy deklarację KONIEC : 0; jeżeli od ROZDZIAL : 15 to piszemy KONIEC: 15 itd. W przypadku programu jednorozdziałowego wystarczy napisać deklarację KONIEC zakończoną nową linią.” Przykłady w JL używają `koniec:0` [JL rozpoznanie, § przykłady].

### 10.2. ZAM-2

Gramatyka [W2 189, def. 1]: `program ::= { ciąg rozdziałów | rozdział } KONIEC [ : całkowita ] (KL)`; `ciąg rozdziałów ::= [ciąg rozdziałów [KONIEC ROZDZIAŁU (KL)]] ROZDZIAŁ : całkowita (KL) rozdział`. Tekst [W2 113–114]: „Deklaracja ROZDZIAŁ określa wypisaną pod nią część programu aż do najbliższej deklaracji ROZDZIAŁ albo KONIEC lub KONIEC ROZDZIAŁU”; „Ostatni wypisany rozdział musi być zakończony deklaracją KONIEC”; „Wykonywanie programu rozpoczyna się od pierwszego wypisanego rozdziału lub rozdziału o nazwie „n”, jeśli program kończy się deklaracją „KONIEC: n”.”; nazwa rozdziału: „liczba naturalna, co najwyżej pięciocyfrowa” (czyli do 99999, a nie 32000 jak w ZAM-41). **Różnica:** ZAM-2 ma osobną deklarację `KONIEC ROZDZIAŁU` po każdym rozdziale poza ostatnim; w ZAM-41 jest „zbędna i pomijana przez translator” [G 327 (Dodatek C h); JL 86: „Deklaracja ta jest pomijana przez translator”; „Pomiędzy poszczególnymi rozdziałami programu nie może występować żadna informacja z wyjątkiem komentarza” [JL 86]; G 326 (Dodatek C e): w ZAM-41 „nie mogą występować żadne informacje między rozdziałami”].

Rozdziały jako takie (`ROZDZIAL`, `IDZ DO ROZDZIALU`, dane między rozdziałami) są w 08.

---

## 11. Zestawienie różnic ZAM-41 ↔ ZAM-2 (↔ M22)

| Zdanie / element | ZAM-41 | ZAM-2 | M22 |
|---|---|---|---|
| Terminologia | zdanie, etykieta | rozkaz, numer | rozkaz, etykieta |
| Etykieta | cyfra + litery/cyfry, 4 znaki, `)` po etykiecie | to samo (spacje nie liczą się) | nazwa z literą (nie `F`), `)` |
| `NASTEPNY` | tak | tak | `0` w trójdrożnym `GDY` |
| `SKOCZ DO [:] e` | dwukropek opcjonalny | brak dwukropka w druku | `SKOCZ DO ET` |
| `GDY a>b`, `=` | `>`/`]`, obie etykiety; zero=zero → `>` fałsz, `=` prawda; różne typy → całkowite na ułamkowe | `>` i `=`; `|A-B|` w skali; brak `<` | `GDY a:b SKOCZ DO m:n:p` |
| `SKOCZ WEDLUG` | `a` — wyrażenie całkowite, od 0 | `I` — zmienna całkowita, od 0 | brak |
| `POWTORZ` — struktura | `POWTORZ [OD e]:i=j(k)l`, `*)` przed, `OD` nieistotne | to samo; `*` z lewej strony numeru; `OD` „nieistotne”, ale używane w regule skoków (6a) | `DLA M=1:2:99` … `POWTORZ M` |
| Parametry | `j` ze znakiem, `k`,`l` wyrażenia | `J,K,L` liczby/zmienne proste (gramatyka: tylko `k` ze znakiem) | wyrażenia, niezmienne w cyklu |
| Test końca | `i=l` / `|k/2|>|i-l|` po ciele | identyczny | `|M - koniec| < krok/2` |
| Wyjście z zasięgu | dozwolone | dozwolone (przerwanie) | zabronione |
| Skok do zasięgu | zabroniony bez inicjalizacji | dozwolony tylko wg reguły 6 | zabroniony |
| Przypisanie wielokrotne | jest (`A(=I,=J)=0`) | brak | brak (nie sprawdzano) |
| `GDY BYL NADMIAR` | wskaźnik stałoprzecinkowy (całkowite) | wskaźnik skali (też ułamki) | nie sprawdzono |
| `GDY KLUCZ` | 24 klucze (0–23), stan 1 | 36 kluczy (0–35), „opuszczony” | nie występuje |
| `STOP` | `STOP [:] e`; kończy program, etykieta obowiązkowa | `STOP α`; zatrzymanie, START wznawia od α | `STOP` bez parametru |
| `KONIEC` | `KONIEC [:][n]`, 0–32000; `KONIEC ROZDZIALU` pomijany | `KONIEC [: n]`, do 5 cyfr; `KONIEC ROZDZIAŁU` osobna deklaracja | nie sprawdzono |
| Koniec wiersza | LF | CR | — |

Dodatek C (G 325–327) wymienia różnice (a)–(j) między ZAM-2 a ZAM-41; dotyczące naszego rozdziału: (d) rejestr kluczy 24 pozycje zamiast 36; (f) koniec wiersza; (h) `KONIEC ROZDZIALU` pomijane; (g) zdania skalowania traktowane jak komentarze; (e) czołówka przed programem i brak informacji między rozdziałami.

---

## 12. Przypadki testowe

W kolumnie „oczekiwany wynik” **kursywą** oznaczono wartości obliczone (źródła nie podają wydruku) — [wniosek]; reszta z druku.

| # | Źródło | Program (skrót) | Oczekiwany wynik |
|---|---|---|---|
| T1 | G 62 | `A=7.6` / `I=A` / `A=I+1` / `I=7.5` (`I` całkowite) | `I` = 8 po `I=A`; `A` = 9. po `A=I+1`; `I` = 8 po `I=7.5` |
| T2 | G 86 | maksimum z `BLOK (7) : A` (§ 4.1) | `Z` = max(`A(0)…A(7)`); po wyjściu `I` = 8 |
| T3 | G 88, G 94 | zerowanie `BLOK (4) : A` przez `GDY I = 4` albo `*)A (I) = 0` / `POWTORZ : I = 0 (1) 4` | `A(0)…A(4)` = 0; po zakończeniu `I` = 4 |
| T4 | G 89 | `SKOCZ WEDLUG I-1 : 1A, NASTEPNY, 1,2A7,- / NASTEPNY, 1A` | `I`=1 → `1A`; 2 → zdanie następne (`2)`); 3 → `1`; 4 → `2A7`; 5 → następne (`2)`); 6 → `1A`; `I`=0 i `I`≥7 nieokreślone |
| T5 | G 218 | `SKOCZ WEDLUG I : 1A, 1C, 1D` przy `I = 2` | wykonuje się `1D` |
| T6 | JL 90–91 | `SKOCZ WEDLUG I : 3,4,5` (`I=0`) i `: 10,13,21` (`I=2`) | `3` oraz `21` |
| T7 | G 101 | `BLOK (3,4) : A,B,C,D`, `A (=I,=J) = 0`, `B (2,=J) = 1`, `C (=I,1) = I`, `D (=J,=I) = A (J,I) + B (J,I)` | `A` wszystkie 20 elementów = 0 (`I` 0..3, `J` 0..4); `B(2,0..4)` = 1; `C(0..3,1)` = 0,1,2,3; `D(2,i)` = 1 (`A`=0, `B(2,i)`=1); pozostałe wiersze `D` zależą od `B`, które w przykładzie nie ma wartości poza wierszem 2; zmienne `I`,`J` po zakończeniu = 0 |
| T8 | G 102 | `BLOK (3,3) : A`, `A (= I, I) = I` | `A(k,k) = k` dla `k = 0..3`; reszta bez zmian |
| T9 | G 102 | `A (I, =I) = I` oraz `A (=I, =I) = 0` | błędne (patrz § 2.2); translator powinien odrzucić drugi (identyczne zmienne), pierwszy daje niezdefiniowane `I` |
| T10 | G 104 | `GDY BYL NADMIAR: NASTEPNY, INACZEJ NASTEPNY` | czyści wskaźnik, wykonanie idzie dalej |
| T11 | JL 88 | `S=0` / `*) S=S+A(K)` / `POWTORZ : K=0 (1) 2`, `A(0)=15, A(1)=35, A(2)=62` | `S` = 112, `K` = 2 po pętli |
| T12 | SB 54 (§ 17) | `S=0` / `*) S=S+A(I)` / `POWTORZ : I=0(1)9` / `DRUKUJ (4.6) : S`, dane `1. -2. 5. 100. 200. 55.5 0. 0.1 0.02 7.` | *S = 366.62*; ciało wykonuje się 10 razy |
| T13 | SB 50 (§ 16) | `*)Y = PWK(1 - X◊X)` / `DRUKUJ (5.5):Y` / `POWTORZ: X = 0.2 (0.2) 0.8` | cztery wydruki: *0.97980, 0.91652, 0.80000, 0.60000*; wyjście przy `X` najbliższym 0.8 (reguła `|k/2| > |i-l|`), nie zależy od błędu 0.2+0.2+0.2+0.2 |
| T14 | SB 59–60 (§ 18) | `BLOK(2,3): A`, `* *) S=S+A(I,J)` / `POWTORZ : J=0(1)3` / `POWTORZ : I=0(1)2`, 12 liczb `-2. 3.5 20. 131.1 -0.051 10.2 / 8.777 1. 155. 56000. -99.9 -40.44` (w pierwszej wersji; druga wersja ma `5600.` w zamian za `56000.`) | *S = 56187.186* (dla 56000.) lub *5787.186* (dla 5600.); `DRUKUJ (4.6)` przy 56187.186 nie zmieści 5 cyfr całkowitych [jedno źródło; sprzeczność w druku danych] |
| T15 | SB 70 (§ 22) | `SILNIA(K)` z `*)GDY I=0:NASTEPNY,INACZEJ 1` / `J=1` / `SKOCZ DO 2` / `1)J=J◊I` / `2)POWTORZ:I=0(1)K`; `N=10`, `M=3`: `C=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))` | `SILNIA(K)=K!` (w tym `0!=1`); `C` = 120 (`DRUKUJ(10):C`) |
| T16 | G 97 | `POWTORZ : Z = -3. (1.) 0.` | ciało dla `Z` = -3., -2., -1., 0. (4 razy) |
| T17 | W2 74–75 | `POWTORZ OD 1: ALFA = 0.(0.05)1.` | 21 wykonań, `ALFA` od 0. do ~1. co 0.05 |
| T18 | G 98 | `POWTORZ OD 3 : L = 0. (-1.) 2.` | nieskończone, chyba że przerwane `GDY` |
| T19 | G 95–96 | przykład `*4) … SKOCZ DO 4 … POWTORZ OD 4 : I = 0 (1) 4` | nieskończona pętla (skok do `4)` zeruje `I`) |
| T20 | W2 63 (ZAM-2) | przykład cechowania: `*1) CZYTAJ:N … *2) A=W(K) … POWTORZ OD 2:K=0(1)L … POWTORZ OD 1:P=1(1)R` | zagnieżdżone pętle z gwiazdkami `*1)`, `*2)` przy zdaniach, `OD n` zgodne z gwiazdką |
| T21 | W2 66 (ZAM-2) | `*1) GDY W(I)=51: NASTEPNY,INACZEJ 2` … `3) POWTORZ OD 1: I=0(1)69` / `TEKST WIERSZY 1: BLAD` / `STOP 1A` | skok na `3)` = wykonanie kroku `POWTORZ`; po 70 próbach tekst `BLAD`, `STOP 1A` |
| T22 | C1 notatki (ZAM-2) | `* * 2) S = 0` / `* 1) S = S + A(I, J) × B(J, K)` / `POWTORZ OD 1 : J = 0(1)M` / `C(I, K) = S` / `POWTORZ OD 2 : I = 0(1)N` / `POWTORZ OD 2 : K = 0(1)L` | iloczyn macierzy; wspólny początek (`* *`) dwóch pętli i wspólna etykieta `2)`; górne granice `M, N, L` (indeksy 0..M) [C1 notatki; źródło niepełne] |
| T23 | G 329, 305 | `POWTORZ : I = N(- 1)0` (z definicji `SUM`/`ILN`) | `I` od `N` malejąco do 0 |
| T24 | G 94 | `GDY ... : ... POWTORZ : J = 0 (1) I` w zasięgu zewnętrznym `I` | `J` od 0 do bieżącego `I` włącznie; granica zależy od zmiennej zewnętrznej |

Dla T12–T15 oczekiwana postać wydruku (format `DRUKUJ (a.b)`) jest w rozdz. 07.

---

## 13. Wskazówki dla implementacji

**Odwzorować dokładnie (bit w bit):**

1. `POWTORZ` całkowite: `i = j` (z `*)`), ciało, `GDY i = l`, `i = i + k`. Test **po** ciele, `l` i `k` obliczane przy każdym teście. Po wyjściu `i = l`.
2. `POWTORZ` ułamkowe: `GDY ABS(k/2) > ABS(i-l)` przed `i = k + i`, na tych samych reprezentacjach co w arytmetyce ZAM-41 (patrz 03). Ostatnie `i` nie musi być równe `l`.
3. Parowanie `*)` z `POWTORZ` pozycyjne (stos), `OD e1` ignorowane (ZAM-41; w ZAM-2 `OD` ma znaczenie przy regule skoków, patrz P5). Wskaźnik `*)` = `i = j` w miejscu wystąpienia; położenie względem etykiety rozstrzyga, czy skok pod etykietę wykonuje inicjalizację (`*) 3)` nie, `3)*)` i `* 3)` tak).
4. Etykieta na zdaniu `POWTORZ` = punkt testu `GDY i = l` (§ 6.5, T15, T21).
5. `GDY a > b`: oba zera → fałsz; `GDY a = b`: oba zera → prawda; różne typy → całkowite do ułamkowego; `a` przed `b`.
6. `SKOCZ WEDLUG`: indeks od 0, nieokreślone poza zakresem 0..n (źródło mówi „nie większą od ilości etykiet”, a ma na myśli ≤ n); proponowany bezpieczny wybór: błąd wykonania lub skok do następnego zdania [wniosek].
7. Wskaźnik nadmiaru stałoprzecinkowego: TAK ustawia tylko zdarzenie nadmiaru; `GDY BYL NADMIAR` czyści go przy odczycie TAK; start programu = NIE [G 103].
8. `GDY KLUCZ`: 24 klucze 0–23 (ZAM-41); numer poza zakresem nieokreślony (źródła milczą). Stan początkowy z zdania czołówki `KLUCZE`.
9. `STOP`: etykieta obowiązkowa składniowo; wykonanie kończy program (ZAM-41); etykieta trafia do komunikatu przyczyny zakończenia. `KONIEC [:][n]` wybiera rozdział startowy.
10. Przypisanie wielokrotne: rozwinąć wg G 99–100 (zmienne kontrolujące od `d` w dół do 0; ostatnia na liście zmienia się najszybciej), wartość prawej strony liczona dla każdej kombinacji osobno (np. `C (=I,1) = I` czyta bieżące `I`).

**Niedookreślone ([wniosek]; zob. pytania otwarte):**
- zasięg unikalności etykiet; kolejność inicjalizacji przy wspólnym początku (`* *)`) gdy parametry zależą od siebie; wykrywanie skoku do wnętrza pętli w czasie translacji (G tylko zakazuje: „niedozwolone”); zachowanie `SKOCZ WEDLUG` poza zakresem; zmiana `k`, `l`, `i` w ciele (ZAM-2 zakazuje zmiany `I` w odcinku wywołanym spoza zasięgu; ZAM-41 nie zakazuje wprost zmiany `i` w ciele, ale G 94 wniosek 3 opisuje skutki).
- Dla interpretera najbezpieczniej: przy translacji sprawdzić 10, 26, 31, 75, 95 (G 378–381), a `POWTORZ` implementować wg rozwinięć G 93, 96 (przekształcenie programu na `GDY` + `SKOCZ DO` jest dokładną specyfikacją).
- Przetłumaczyć przykład macierzowy G 94 bez gwiazdek jako błąd 10 zamiast „domyślać się” wskaźników.

---

## 14. Pytania otwarte

- **P1.** Co dzieje się, gdy wykonanie dojdzie do `KONIEC` bez `STOP` (np. zabraknie `STOP`)? G 107: `STOP` „musi być ostatnim wykonywanym zdaniem”; C1 27: ostatnim wykonanym rozkazem jest `STOP`. Żadne z przeczytanych źródeł nie opisuje zachowania przy dojściu do `KONIEC`. Dodatek L G (przyczyny zakończenia >500) i część II nie były sprawdzane pod tym kątem.
- **P2.** Zasięg unikalności etykiet w ZAM-41 (cały program, rozdział czy podprogram). W2 103 podaje podprogram/rozdział dla ZAM-2; G 380–381 (błąd 75) milczy. [wniosek: jak w ZAM-2].
- **P3.** Kolejność obliczania indeksów lewej strony przypisania względem prawej (niewidoczna bez efektów ubocznych; ważna dla funkcji z efektami, np. `SEL`, `CZD`).
- **P4.** `SKOCZ WEDLUG`: G 89 „nie większą od ilości etykiet na liście” (zakres 0..n+1 przy numeracji od 0). Zgodnie z przykładami zakres to 0..n; poza nim wynik „nieokreślony” [G 89].
- **P5.** ZAM-2: czy translator sprawdzał zgodność `OD α` z położeniem gwiazdki? W2 127: „OD α nie posiadają istotnego znaczenia”, a W2 129–132 używa `OD α` w regułach skoków i przykładzie błędnym `*51) *44) … POWTÓRZ OD 51 … OD 44` [sprzeczność w opisie ZAM-2; G 92 wprost mówi, że w ZAM-41 etykiety `OD` są nieistotne i zasięgi powstają pozycyjnie].
- **P6.** Kolejność inicjalizacji `i = j` przy wspólnym początku `* *)` (pętla zewnętrzna vs wewnętrzna) przy zależnych parametrach `j`. G 91 nie rozstrzyga; dla `j` będącego stałą lub zmienną niezależną nie ma znaczenia.
- **P7.** Przykład W2 125: `0.01(0.01)1` — `1` bez kropki, mimo wymogu jednakowego charakteru; C1 (notatki) `1.`. Nie wiadomo, czy translator ZAM-2 dopuszczał mieszanie typów stałych, czy to błąd druku [W2 125; C1 58 (notatki)].
- **P8.** Który koniec 24-bitowego rejestru kluczy to klucz 0 (G 105, JL 92 rysunek: klucz 16 = „17 pozycja”) — nie wpływa na semantykę języka, tylko na interfejs operatora.
- **P9.** `KONIEC:O` w SB (litera O czy zero): SB 15 i 89 podają `KONIEC:O` jako „rozkaz kończący program, w którym nie podano nazwy rozdziału”, G wymaga `n` liczbowego lub braku. Prawdopodobnie pierwsza litera `O` w druku maszynowym to cyfra `0` [wniosek; SB 15–16, 89 vs G 219; JL pisze `koniec:0`, JL rozpoznanie].
- **P10.** G 103 i 105 piszą `e1,,` (podwójny przecinek) w postaci ogólnej, a Dodatek D (G 329) `1E, INACZEJ 2E`; treść identyczna, prawdopodobnie druk. Czy translator tolerował pusty element listy — brak informacji.
- **P11.** Kierunek relacji w `GDY` SB: `]` = „większe” (SB 44, 91) i JL (`>` w Ferrantim ↔ `]` w M2); brak odrębnego `≥`.
- **P12.** M22: nie sprawdzano `GDY BYL NADMIAR`, `GDY KLUCZ`, `KONIEC` i przypisania wielokrotnego (brak w przeczytanych fragmentach PDF 15–38); brak w rozdziale celowo.
- **P13.** Czy `NASTEPNY` jako etykieta w `STOP` wywołuje komunikat „STOP NASTEPNY” w post mortem jak w G 288 (tak, przykład 3 G 288) — a co z etykietą, której nigdzie nie ma (`STOP 1A` bez `1A)`): G 108 wprost dopuszcza.
