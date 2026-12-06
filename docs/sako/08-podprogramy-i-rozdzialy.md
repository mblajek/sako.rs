# 08. Podprogramy, funkcje definiowane i rozdziały

Rozdział opisuje zdania `PODPROGRAM`, `PODSTAW`, `WROC`, formułę operacyjną jako wywołanie, funkcję definiowaną (wywołanie w wyrażeniu i przypisanie jej wartości), a także podział programu na rozdziały (`ROZDZIAL`, `IDZ DO ROZDZIALU`, `KONIEC : n`). Najważniejsza jest sekcja 4, o przekazywaniu argumentów i wyników, bo od niej zależy semantyka interpretera.

**Źródła główne.** ZAM-41: G (PDF 180–220, Dodatek F 354–356, ZAKO 287–291, błędy 378–382), SB (§ 8–10, 20–26, PDF 24–30, 64–82), JL (PDF 83–90, 143–145, 61–63). ZAM-2: W2 (PDF 113–116, 133–134, 139–141, 189–196, 210–211; przykłady 69–92), C1 (PDF 46–51). Rozdział 5 W2 „Podprogramy w języku SAKO" (PDF 156–171) i rozdz. 4 C1 (druk 81–95) **nie zostały w pełni opracowane**; informacje z tych rozdziałów pochodzą z notatek i są oznaczone „(notatki)". M22: PDF 20–23, 33–35, 43–45, 59–60.

Odesłania: sterowanie i `KONIEC` w programie jednorozdziałowym → [05-zdania.md](05-zdania.md) (§ 10); funkcje standardowe → [04-wyrazenia.md](04-wyrazenia.md) (§ 4); deklaracje `BLOK`, `STRUKTURA`, `CALKOWITE` i przydział pamięci → [06-deklaracje-i-pamiec.md](06-deklaracje-i-pamiec.md); typy liczb → [03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md); bęben → 09-beben-tasmy.md; `BIBLIOTEKA`, czołówka, `POST MORTEM` → 10-system-translator.md.

---

## 1. Pojęcia

| Pojęcie | Znaczenie | Źródło |
|---|---|---|
| **program główny** | ciąg zdań od początku programu (rozdziału) do pierwszego zdania `PODPROGRAM` (lub do `ROZDZIAL`/`KONIEC`, gdy podprogramów brak) | [G 193] [pewne] |
| **podprogram** | ciąg zdań od zdania `PODPROGRAM` do następnego `PODPROGRAM`, `ROZDZIAL` lub `KONIEC` (wyłącznie); „pierwszy w sensie kolejności występowania i w sensie kolejności wykonywania” | [G 192; C1 48; W2 114] [pewne] |
| **operacja** | w terminologii W2/C1: odwzorowanie układu argumentów na układ wyników `(u, v, ..., w) = f (x, y, ..., z)`; gdy wynikiem jest jedna liczba, operacja jest **funkcją** `u = f (x, ..., z)` | [W2 159 (notatki); C1 druk 85–90 (notatki)] [pewne] |
| **formuła operacyjna** | zdanie wywołujące podprogram: `([w1,...,wn]) = n [([a1,...,am])]` | [G 180] [pewne] |
| **funkcja definiowana** | podprogram bez listy wyników, wołany w wyrażeniu arytmetycznym `n (a1,...,am)`; ma wartość; „Funkcja nie jest zdaniem — jest wyrażeniem arytmetycznym, które posiada wartość” | [G 187, 195] [pewne] |
| **funkcja języka** | funkcja standardowa (`SIN`, `MAX`, …), z góry nazwana, o ustalonym typie; jej podprogram jest dołączany automatycznie | [G 40; 04 § 4] |
| **parametr formalny / argument aktualny** | nazwy ze zdania `PODPROGRAM` vs. wielkości z formuły operacyjnej, funkcji lub `PODSTAW`; „nazwy nie będące formalnymi będziemy czasami nazywać aktualnymi” | [G 181, 193] |
| **rząd operacji** (ZAM-2) | operacja bez argumentów-operacji ma rząd I; operacja, której argumentem jest operacja rzędu N, ma rząd N+1 (np. „krok całkowania” — II); funkcjonał to operacja II rzędu z jednym wynikiem | [W2 160–161 (notatki); C1 druk 86 (notatki)] |
| **stopień podprogramu** | podprogram wołany z programu głównego ma stopień I, wołany z podprogramu I stopnia — II itd.; stopień zależy od użycia w danym rozdziale | [W2 158 (notatki); M22 22] |

Różnica stylu: G wprost definiuje „formułę operacyjną” i „liczenie wartości funkcji” jako dwa sposoby uruchomienia tego samego podprogramu. Funkcja może też być wywołana jako formuła operacyjna z pustą listą wyników, gdy interesują nas tylko zmiany bloków: „Taka formuła operacyjna ma pustą listę wyników a po prawej stronie znaku równości występuje funkcja.” [G 187–188]. Przykład błędu: `F (*B)` „to nie jest zdanie, należy napisać: `( ) = F (* B)`” [G 188].

W języku SAKO **nie ma zmiennych globalnych**. Rozdział 4 omawia to dokładniej.

---

## 2. Zdanie `PODPROGRAM`

### 2.1. Postać

ZAM-41 [G 192]:

```
PODPROGRAM: [([w1,w2,...,wn])]= n [([a1,a2,...,am])]
```

- `w_i` — wyniki formalne: nazwa zmiennej prostej lub nazwa bloku z `*`;
- `a_j` — argumenty formalne: nazwa zmiennej prostej, nazwa bloku z `*`, albo nazwa funkcji (podprogramu) z parą nawiasów `F()`;
- `n` — nazwa podprogramu.

Z rozbioru nawiasów w druku wynikają **dwie grupy podprogramów** [G 195] [pewne]:

1. **Definiujące funkcję** — bez listy wyników i bez `=`: `PODPROGRAM : n [([a1,...,am])]`. Wartość nadaje się zdaniem `n ( ) = wyrażenie` (sekcja 5).
2. **Definiujące formułę operacyjną** — z listą wyników: `PODPROGRAM: ([w1,...,wn]) = n [([a1,...,am])]`.

Przykłady poprawne z druku [G 198]:

```
PODPROGRAM : ALARM            (bezargumentowa funkcja o nazwie ALA)
PODPROGRAM : ALA              (jak wyżej)
PODPROGRAM AL1 (A, * B,F())   (trójargumentowa funkcja: A - zmienna prosta, B - blok, F - funkcja lub podprogram podstawione przez nazwę)
PODPROGRAM : ( )= ALARM( )    (bezargumentowa formuła operacyjna o nazwie ALA)
PODPROGRAM : (A,* B) = F (C, * D,F1())   (wyniki: zmienna A i blok B; argumenty: C, blok D, funkcja F1)
```

Przykłady błędne [G 199]:

```
PODPROGRAM : ALA (A (3)* 2)        (wyrażenie nie może być parametrem formalnym)
PODPROGRAM : (A,* B) = F (A, *D,F1())   (nie mogą być identyczne nazwy na liście wyników i liście argumentów)
```

Uwagi o zapisie [wniosek z przykładów G]:
- Przykład `PODPROGRAM AL1 (...)` ma brak dwukropka [G 198]. Dwukropek w innych zdaniach jest „nieistotny” (np. `ROZDZIAL`, `KONIEC`), więc prawdopodobnie jest też opcjonalny tutaj. G nie mówi tego wprost [jedno źródło].
- G ma w przykładzie postać `PODPROGRAM: = F (A1, * C1, * B1)` (lista wyników pusta, bez nawiasów) [G 203]. W formule wywołującej pustą listę wyników **zawsze** zapisuje się jako `( )` [G 184]. Obie postacie (`( )=` i `=`) należy w nagłówku akceptować [wniosek].
- SB ma w jednym miejscu `PODPROGRAM;SILNIA(K)` (średnik) [SB 70] i `PODPROGRAM:CALKA(A;B,F())` [SB 79]. Wygląda to na błędy druku; oba odczyty są niepewne.

ZAM-2 (C1, W2) [C1 48; W2 115]:

```
PODPROGRAM : lista wyników = nazwa (lista argumentów)
PODPROGRAM : (U, V, W) = TRY (X, Y, Z)
PODPROGRAM : (*A) = MN MACIERZY (*B, *C, N, M, L)
PODPROGRAM : CAŁKA (A, B, F ( ), H)
```

Wyniki mogą być „liczbami, blokami”, argumenty „zmiennymi, blokami, podprogramami, funkcjami”, przy czym „Aby odróżnić nazwy bloków od zmiennych, na liście przed nazwami bloków stawiamy gwiazdkę. Aby odróżnić zmienne od nazw podprogramów i funkcji, po ich nazwach stawiamy parę nawiasów” [C1 48; W2 115]. „Kolejność występowania na listach argumentów i wyników jest ustalona i nie może ulegać zmianom” [C1 49; W2 115].

### 2.2. Gdzie stoi i czym się kończy

- Podprogramy pisze się **po programie głównym**, w tym samym rozdziale, w dowolnej kolejności względem siebie [G 192–193; SB 25, 27; JL 84; W2 70; W2 notatki 165]. „Podprogram definiujący funkcję pisze się po programie głównym” [SB 25]; „Wszystkie podprogramy piszemy w dowolnej kolejności po zakończeniu programu głównego” [SB 27].
- Kończy się zdaniem `WROC` jako **ostatnim wykonywanym** zdaniem; w szczególnych przypadkach może to być `STOP` „wtedy, gdy powrót do programu lub podprogramu jest zbędny” [G 195–196] [pewne]. Fizycznym końcem podprogramu jest następne `PODPROGRAM`, `ROZDZIAL` lub `KONIEC` [G 192].
- `KONIEC` jest **raz na cały program** (lub rozdział końcowy), nie po każdym podprogramie; w przykładach G `KONIEC` stoi po ostatnim podprogramie [G 197].
- Wykonanie „spadające” z końca programu głównego do pierwszego zdania podprogramu, albo z podprogramu bez `WROC` do następnego podprogramu, jest błędem programisty. G podaje przykłady błędnej budowy: po `Z = 2` „program się nie zatrzyma ani nie wykona zdania 4”, po `C (2) = 1` „nie nastąpi powrót do programu głównego” [G 197–198]. Co dokładnie robi interpreter, to [niedookreślone]; rekomendacja w sekcji 11.
- Program główny „zaczyna się wykonywać zawsze poczynając od pierwszego zdania i ostatnim jego wykonywanym zdaniem z zasady powinno być zdanie `STOP`” [G 195].

### 2.3. Nazwy

| Reguła | Źródło |
|---|---|
| Identyfikują **pierwsze 3 znaki** nazwy funkcji definiowanej, podprogramu i funkcji języka (`ALARM` ≡ `ALA`). Nazwy zmiennych i bloków — pierwsze 4 | [G 32 (def. Nazwa); G 40; G 192 przykł.] [pewne] |
| W identyfikatorze nazwy (ZAM-2) „własność identyfikującą posiadają tutaj trzy pierwsze znaki, nie licząc spacji”; nazwy podprogramów zawierają spacje (`MN MACIERZY`, `KROK RK`, `PRAWE STRONY`) | [C1 48; W2 115; W2 90] |
| ZAM-41: nazwa to „ciąg liter i cyfr, którego pierwszym znakiem jest litera”; spacji w nazwie nie przewidziano | [G 32] |
| JL: „PKW – nazwa podprogramu mogąca składać się najwyżej z trzech znaków” — uproszczenie; wszystkie przykłady JL mają 3 znaki, a G i SB dopuszczają dłuższe nazwy (`DLUGOSC`, `SILNIA`, `ILOCZYN` w SB) | [JL 84] vs [G 32; SB 25–30, 64–70] |
| Nazwa podprogramu nie może być identyczna z nazwą funkcji języka (po skróceniu do 3 znaków); błąd translacji 101. Przykład błędny: `SINUS (1.7)` ≡ funkcja `SIN` | [G 40, 382] [pewne] |
| SB podaje listę zastrzeżonych nazw: `SIN, COS, TG, ASN, ACS, ATG, PWK, PWS, LN, EXP, ABS, ENT, DIV, MOD, SUM, ILN, DOL, ODL, SEL, MAX`. Dodatek B G ma dalsze (`ARC`, `MIN`, `SGN`, `CHR`, `BTM`, `ADR`, `ELM` …) | [SB 25] vs [G 298–315] |
| G Dodatek C (i): zbiór funkcji języka powiększono; „podprogramy lub funkcje definiowane o takich samych nazwach jak nazwy funkcji języka, będą błędnie tłumaczone” (przy adaptacji programów ZAM-2) | [G 327] |
| Dwa podprogramy o tej samej nazwie: błąd 76 „Już wystąpiło zdanie PODPROGRAM ze wskazaną nazwą funkcji” (JL 162: „Powtórna deklaracja podprogramu”) | [G 381; JL 162] |
| Wywołanie nieistniejącego podprogramu: błąd 98 „Brak deklaracji BLOK lub PODPROGRAM” | [G 381; JL 162] [wniosek co do przyczyny] |
| M22: nazwa funkcji definiowanej zaczyna się zawsze od litery `F` | [M22 20] |
| „Jedynymi wspólnymi nazwami występującymi w całym programie są nazwy aktualnych funkcji języka lub podprogramów” | [G 193] |

Jeśli nazwa formalna ma być całkowita, wymienia się ją na liście `CALKOWITE` w podprogramie, „według tych samych zasad jak dla nazw występujących w programie głównym”; nazwy formalne „mogą być przemieszane z nazwami aktualnymi” [G 194]. Dotyczy to również nazw formalnych bloków (`CALKOWITE : B` w przykładzie `PODPROGRAM : F1 (* B)`) [G 197].

Gwiazdki w `CALKOWITE` przed nazwą bloku formalnego mogą stać [G 197 przykł.; JL 63 (`CALKOWITE:NRST,ZO,BTM,?A,LICZ,Z`, gdzie `?A` oznacza `*A`); W2 121 (`CALKOWITE : L, L1, *K2, TRY( )`)].

### 2.4. Jak mają się formalne do aktualnych

- „Nazwy formalne deklarowane są przy pomocy zdania `PODPROGRAM` i muszą być różne od nazw aktualnych występujących w rozważanym podprogramie” [G 193]. Oznacza to, że formalne i lokalne nie mogą się pokrywać.
- Zmienne formalne z listy **argumentów** „powinny posiadać wartości i można je ewentualnie zmieniać”; zmienne formalne z listy **wyników** „po wywołaniu podprogramu nie posiadają wartości” [G 194].
- „W przypadku zmiennej indeksowanej będącej elementem bloku formalnego posiadającej wszystkie indeksy równe zero, listy indeksów opuszczać nie wolno” [G 195]. Błąd 37: „Element bloku formalnego wystąpił bez indeksów” [G 380].
- Etykiety w podprogramach i programie głównym mogą się powtarzać [G 193]; etykieta dotyczy jednostki, w której stoi. W przykładzie W2 etykieta `1)` występuje i w programie głównym, i w podprogramie `WP` [W2 69–70].

---

## 3. Wywołanie podprogramu

### 3.1. W wyrażeniu (funkcja)

```
n (a1, a2, ..., am)            (wyrażenie arytmetyczne; G 187)
```

- Lista argumentów aktualnych ma „postać taką samą jak lista argumentów aktualnych formuły operacyjnej”.
- Funkcja bezargumentowa lub taka, której argumenty już podstawiono: w nawiasach musi stać **kropka**: `F(.)` [G 187]. Dla formuły operacyjnej wolno pominąć nawiasy: `= n`, `= n ( )`, `= n (·)` są równoważne [G 184]; dla funkcji — nie.
- Obliczenie funkcji „przerywa się liczenie wartości wyrażenia, wykonuje się podprogram i wraca, aby kontynuować przerwane obliczenie. Funkcja otrzymuje wartość w momencie powrotu z podprogramu” [G 202].
- Typ wartości funkcji ustala zdanie `CALKOWITE` w programie wołającym: „Typ funkcji (ułamkowy czy całkowity) zależy od tego, czy nazwa funkcji jest parametrem zdania `CALKOWITE`” [G 39–40; SB 70; W2 121]. Typ wartości, którą podprogram faktycznie ustawia, zależy od wyrażenia w zdaniu `n ( ) = …` (sekcja 5). „Typ funkcji musi być taki sam, jak typ wartości otrzymanej w wyniku wykonania podprogramu” [G 187].
- Funkcję można wołać z innego podprogramu: „Takie postępowanie jest dozwolone!” (`TH() = SH(X)/CH(X)`) [SB 28] [pewne]; M22 [PDF 22]: podprogramy wołane muszą być napisane wcześniej.
- **Kolejność:** „W procesie podstawiania są najpierw obliczane wartości tych argumentów, które są wyrażeniami arytmetycznymi i w tej kolejności, w jakiej występują one na liście” [G 181]. Przykład: `A = SI (B+2, SI (C,D))` — najpierw `B+2` i wewnętrzne `SI (C,D)`, potem zewnętrzne [G 188]. Efekt uboczny funkcji na blok jest widoczny dla reszty wyrażenia, np. `A = B (1) + F (*B) + B (1)` z `B1 (1) = 2` w podprogramie, przy `B (1) = 3` przed zdaniem: pierwszy składnik `B (1)` ma wartość 3, a trzeci 2 [G 202]. „Przy wykorzystywaniu powyżej opisanych efektów należy zwrócić baczną uwagę na kolejność wykonywania się działań” [G 202]. Wniosek: operandy sumy są liczone od lewej do prawej [wniosek z przykładu].
- Funkcję można też wywołać jako formułę operacyjną z pustą listą wyników: `( ) = F (A, *B)`; wartość funkcji jest wtedy pomijana [G 188].

### 3.2. Formuła operacyjna

```
([w1,w2,...,wn]) = n [([a1,a2,...,am])]
```

- Lista wyników: tylko nazwy zmiennych prostych i bloków z `*` (kropka na liście wyników jest błędem: `(.) = F1 (., ., *C)`) [G 186].
- Lista argumentów: wyrażenia arytmetyczne, nazwy bloków `*B`, nazwy funkcji/podprogramów `F()`, kropka [G 180].
- Gdy lista wyników składa się z samych bloków, jest równoważna forma łączna `( ) = n (a1,...,am, w1,...,wn)`; „forma ta jest niezbędna w przypadku stosowania zdania `PODSTAW` gdy zależy nam na podstawieniu wyników” [G 184].
- Kolejność faz (G 180–183): (1) obliczenie argumentów-wyrażeń, (2) podstawienie argumentów, (3) podstawienie wyników, (4) wywołanie podprogramu, (5) po wykonaniu — „pobranie” wartości zmiennych prostych z listy wyników formalnych i nadanie ich zmiennym z listy wyników formuły.
- Po powrocie sterowanie przechodzi do **następnego zdania** po formule [G 191].

Przykłady poprawne [G 184–185]:

```
BLOK (50) : B,C
1)(*C) = FORMULA (A, * B)
(*C) = FORM (K)         (nie podstawiać wartości dla * CB)
(*C) = FORM (., * C)    (a przy tym wykonaniu wartości dla AA nie podstawiać)
PODPROGRAM (* C1) = FOR (AA, * CB)
   STRUKTURA (40) : C1,CB
```

„W przykładzie 1) wartość zmiennej prostej A (wyrażenie arytmetyczne) zostanie nadana zmiennej formalnej AA, bloki B i CB będą reprezentowały to samo pole; również dotyczy to bloków C1 i C.” [G 185]. Kolejne przykłady [G 185]:

```
( )= FOR (SIN (X), *B,*C)  (funkcja SIN podstawiona przez wartość)
( )= FOR (SIN (.), *B,*C)  (też przez wartość; argument podstawiony wcześniej)
( )= F1 (SIN ( ), *B,*C)   (SIN podstawione przez nazwę — byłoby błędne dla FOR, bo tam parametr formalny jest zmienną prostą)
```

Błędne użycia [G 186]:

```
(.) = F1 (., ., *C)          (na liście wyników nie może wystąpić kropka)
(A)  = FOR (*B,K)            (niezgodność rodzai argumentów)
(* C) = FOR (Z, * B)         (niezgodność typów Z i AA: w podprogramie brak CALKOWITE: AA)
( ) = FOR (A, * B, * D, * C) (zbyt dużo argumentów)
```

Błędy funkcji [G 188]:

```
Z = F (B)       (pominięto gwiazdkę, argument formalny jest blokiem)
Z = F1 (MAX( )) (funkcji języka MAX nie wolno podstawiać przez nazwę)
```

### 3.3. `PODSTAW`

```
PODSTAW : n (a1,a2,...,am)
```

- „Zdanie to powoduje podstawienie argumentów aktualnych do podprogramu definiującego funkcję lub formułę operacyjną. Zdanie `PODSTAW` nie powoduje wykonania podprogramu.” Podstawianie „przebiega tak samo jak w formule operacyjnej”. „Przy pomocy `PODSTAW` nie można podstawiać elementów listy wyników, chyba że jest ona przedłużeniem listy argumentów” (forma łączna) [G 189].
- Kropka na pozycji oznacza „nie podstawiaj”; „należy rozumieć, że podstawienie takie nastąpiło już poprzednio np. przy pomocy zdania `PODSTAW`”. Kropki po ostatnim podstawianym argumencie można pominąć [G 183; W2 140; SB 76; C1 70 (notatki)].
- Podstawione argumenty **pamiętane są między wywołaniami**: „Podstawione argumenty zachowują swoją wartość aż do wykonania kolejnego podstawienia. Tak więc zmiana jednego argumentu w podprogramie nie wymaga dokonania wszystkich pozostałych podstawień” [W2 140]. Analogicznie G 195–196: „w podprogramach wartości podstawione dla argumentów formalnych nie ulegają zmianie jeżeli sam podprogram nie zmienia lub nie nastąpiło w międzyczasie ponowne podstawienie” [G 196].
- Jeżeli wszystkie argumenty podstawiono `PODSTAW`-em, to w wywołaniu „jednak jedną kropkę należy zostawić”: `(*T)=SU(.)` [SB 76]. W formule operacyjnej `(U, V) = TRANS (.)` [W2 notatki 170].
- Przykłady G [G 189–190] (poprawne):

```
BLOK (1) : B,C
PODSTAW : F (A, ., *B)
(*C) = F( ., K)     (wykonane dla listy argumentów: A,K, * B)
( )= F (., K, ., * C)  (równoważne powyższemu; drugiej kropki nie wolno opuszczać)
(*C) = F( ., R)     (jeżeli podprogram nie zmienia B, wykonane dla A,R, * B)
(*C) = F (M)        (teraz dla M,R, * B)
PODSTAW : F (A,K, * B, * C)
( )= F              (te dwa zdania są równoważne (* C) = F (A,K, * B))
```

- Z PODSTAW korzysta się, by „uniknąć zbędnych podstawień” [G 203–204], oraz do przekazywania parametrów do funkcji wywoływanej przez inny podprogram: np. podstawianie `ALFA` jako drugiego argumentu funkcji podcałkowej `G`, której zmienną całkowania dostarcza `CALKA` [SB 78–80; W2 75; W2 notatki 168–171].
- „Należy tu jednak pamiętać, że w trakcie wykonywania się podprogramu ewentualna i niezamierzona zmiana wartości argumentów podstawionych przez `PODSTAW`, może prowadzić do niepożądanych skutków” [G 204].
- `PODSTAW` nie wolno stosować do argumentów funkcji `MAX`, `MIN` i spokrewnionych; dla nich „funkcja może być podstawiona tylko przez wartość a argumenty do tej funkcji nie mogą być podstawiane przy pomocy zdania `PODSTAW`” [G 302 (Dodatek B, MAX)].

### 3.4. `WROC`

```
WROC
```

- „Bezparametrowe zdanie `WROC` może wystąpić tylko w podprogramie a wykonanie go powoduje zakończenie pracy podprogramu i powrót do programu wywołującego” [G 191] [pewne].
- „Powrót następuje do następnego zdania, jeżeli podprogram był wywoływany przy pomocy formuły operacyjnej. Natomiast powracamy do liczenia wartości wyrażenia, jeżeli wywołanie nastąpiło poprzez funkcję” [G 191].
- „W podprogramie może wystąpić więcej niż jedno zdanie `WROC`” [G 191]. Przykład W2: funkcja `WP` ma dwa `WROC` w dwóch gałęziach [W2 70]. Przykład G: podprogram z `WROC` w środku i na końcu, z `SKOCZ DO 1` [G 197].
- `WROC` w programie głównym: błąd translacji 32 „Wystąpiło zdanie `WROC` w programie głównym” [G 379; JL 162].
- Podobnie zdanie `F( ) = ...` w programie głównym: błąd 34 [G 380; JL 162].
- ZAM-2: „Rozkaz `WRÓĆ` jest ostatnim wykonywanym rozkazem podprogramu. Przejście następuje do tego miejsca programu wywołującego, w którym nastąpiło wywołanie podprogramu” [W2 133–134].
- Do zakończenia pracy bez powrotu używa się `STOP` [G 196].

---

## 4. Przekazywanie argumentów i wyników

To jest najważniejsza część dla interpretera. Zestawienie z G (PDF 181–183, 193–196, 200–206) i potwierdzeń w SB, W2, JL.

### 4.1. Zasada ogólna: pozycyjnie, bez kontroli typów

> „O tym, jakie argumenty aktualne będą przyporządkowane, którym parametrom formalnym, decyduje tylko kolejność występowania jednych i drugich na listach … W procesie podstawiania nie analizuje się odpowiedniości rodzajów argumentów i typów; programista powinien sam zapewnić tę odpowiedniość.” [G 181] [pewne]

> „Nazwy argumentów natomiast mogą się różnić między sobą, byle ich porządek i znaczenie było to samo.” [W2 70]

Zgodność **typów**: „argument aktualny musi być tego samego typu co argument formalny; w procesie podstawiania nie następuje zmiana typów” [G 181]. Zgodność **rodzai**: formalna funkcja ↔ aktualna funkcja lub podprogram; formalny blok ↔ blok; formalna zmienna prosta ↔ wyrażenie arytmetyczne; „o rodzaju argumentu aktualnego decyduje występowanie gwiazdek i nawiasów” [G 181].

Dowód, że **konwersji nie ma**: przykład J z W2 [W2 211] — program `Z=LOS(*PIES,R,W)` z `R=6` całkowitym i formalnym `K` ułamkowym (brak `CALKOWITE` w `LOS`). Wypis pokazuje, że `K` zawiera bity całkowitego 6 (`+0.0000000028` jako ułamek) [W2 211] [pewne dla ZAM-2]. Ten sam efekt dla ZAM-41: „Argument funkcji COS nie jest liczbą ułamkową. Prawdopodobnie zmienna podstawiona do funkcji, nie otrzymała jeszcze wartości” [G 387, błąd CA].

SB nakłada wymóg wprost: „Należało przy tym dbać o to, by wprowadzana wartość była całkowita, jeśli tak ją określono w podprogramie (lub ułamkowa, gdy w podprogramie jest ona ułamkowa)”. Nie wolno `(*T)=SU(*U,*V,2.0)` ani `(*T)=SU(*U,*V,6/3)`, wolno `(*T)=SU(*U,*V,ENT(6/3))`, „bo funkcja ENT ma wartość całkowitą” [SB 75–76] [pewne].

### 4.2. Tabela rodzajów argumentów

| Rodzaj formalny | Rodzaj aktualny | Sposób | Skutek | Źródło |
|---|---|---|---|---|
| zmienna prosta `A` | wyrażenie arytmetyczne (w tym stała, zmienna, wywołanie funkcji) | **przez wartość** | wartość obliczona przed wywołaniem; typ = typ wyrażenia; „wartości argumentów będących wyrażeniami mogą być tylko pobierane”; zmiana formalnej nie wpływa na aktualną | [G 181, 183, 194] |
| blok `*B` | nazwa bloku `*X` | **przez nazwę** | „obie nazwy … będą reprezentowały to samo pole. Dokładniej, początki pól … będą takie same, natomiast struktura bloku formalnego … pozostanie nadal nieokreślona i powinno się ją zadeklarować w podprogramie”; wartości nie są kopiowane; zmiany widoczne w bloku aktualnym | [G 182] |
| funkcja `F()` | funkcja lub podprogram `G()` (podstawienie **przez nazwę**) | nazwa + dotychczas podstawione parametry | wołanie formalnej oblicza aktualną; wymagana zgodność typów i rodzai argumentów, **liczba argumentów może być różna** | [G 182] |
| funkcja `F()` | `G(argumenty)` w postaci wartości, np. `SIN(X)` | **przez wartość** | to po prostu wyrażenie arytmetyczne, tylko dla formalnej zmiennej prostej | [G 182, 185] |
| dowolny | kropka `.` | brak podstawienia | pozycja zachowuje poprzednio podstawioną wielkość | [G 183] |

Dodatkowe szczegóły:

- **Funkcja przez wartość czy przez nazwę.** „Podstawienie funkcji przez wartość ma miejsce wtedy, gdy stanowi ona wyrażenie arytmetyczne tj. gdy w nawiasach po nazwie występują argumenty (co najmniej kropka dla funkcji bezargumentowej). Podstawienie zaś przez nazwę następuje wtedy, gdy w nawiasach po nazwie nie występuje żaden argument.” „Podprogram (podprogram definiujący formułę operacyjną) podstawiamy tylko przez nazwę.” [G 182] [pewne]
- Nie wszystkie funkcje języka można podstawiać przez nazwę: Dodatek B G zalicza `MAX, MIN, MOD, DIV, SGN, ABS, ENT, SUM, ILN, CHR, BTM, ADR, ELM` do podstawianych tylko przez wartość; a `ODL` „musi być wywołana poprzez formułę operacyjną”; `SEL` jak `DOL` (wartość lub nazwa) [G 302–312]. W ZAM-2: C1 wyklucza `MAX, MIN, MOD, ABS, SGN, ENT`, W2 dodatkowo `DIV, SKL` [C1 49; W2 115].
- **Bloki jednoelementowe** (`BLOK (0) : A,B,C`) „można podstawiać przez wartość lub przez nazwę ale zgodnie z rodzajem odpowiednich argumentów formalnych”: `( )= F (A, * B, . , * C)` [G 185]. W ten sposób zmienną prostą można przekazać **przez nazwę** (referencję): deklaruje się ją jako `BLOK (0)` i podaje z `*`, a w podprogramie `STRUKTURA (0)` lub równoważnie [wniosek z G 185].
- **ADR**: „Wartość funkcji `ADR` może posłużyć do podstawienia przez nazwę nie tylko bloków lecz również zmiennych prostych i elementów bloków”: `()= F (ADR (A))` ≡ `()= F (*A)`; `()= F (ADR (B) + 8)` to blok zaczynający się 8 miejsc dalej; „na wartości funkcji można wykonywać działania, które nie zmieniają wartości stałej niezależnej” [G 308–309] [ZAM-41].
- **Pole (część bloku).** Przykład G [G 206]:

```
BLOK (6,3) : A,B
1) ( )= F(*A, 7 ◇ 4)
2) ( )= F(*B, 7 ◇ 4 ◇ 2)
PODPROGRAM : ( )= F(*A,N)
CALKOWITE : N,I
STRUKTURA (N-1) : A
 A (=I) = 0
 WROC
 KONIEC
```

  „zbudowaliśmy podprogram, który powoduje przesłanie wartości zero do wszystkich elementów zadanego mu bloku (patrz formuła operacyjna 1) lub do pola (patrz formuła operacyjna 2). Blok lub pole zadawane jest przy pomocy dwóch parametrów: 1. blok jest podstawiony przez nazwę 2. liczba całkowita określająca ilość elementów bloku; jest podstawiona przez wartość.” (`7◇4` = 28 = liczba elementów `BLOK (6,3)`; `7◇4◇2` = 56 przekracza rozmiar `B`, więc „pole” sięga poza `B`.) [G 206] [pewne co do kontraktu; mechanizm przekroczenia — niewyjaśniony, patrz Pytania otwarte]. `◇` w tekście G oznacza mnożenie.

### 4.3. Blok formalny wymaga `STRUKTURA`

- „Jeżeli parametrem formalnym jest nazwa bloku, to po zadeklarowaniu jego typu (jeżeli ma być całkowity), należy określić jego strukturę. Zakłada się, że pole pamięci dla bloku zostało zarezerwowane i należy podać ilość wymiarów i zakresy indeksów przy pomocy zdania `STRUKTURA`. … zamiast deklaracji `BLOK` rezerwującej pole musi wystąpić (najlepiej na początku podprogramu) zdanie `STRUKTURA`.” [G 194]
- „Na liście zakresów indeksów zdania `STRUKTURA`, mogą wystąpić w wyrażeniach arytmetycznych parametry formalne, co pozwala na przekazanie do podprogramu informacji o wymiarach podstawionego aktualnie bloku.” [G 194] Przykłady: `STRUKTURA (N-1) : A` z `N` formalnym [G 206]; `STRUKTURA (N) : R,X,Y` [SB 73]; `STRUKTURA (N, M) : A` [W2 notatki 164].
- `STRUKTURA` jest **zdaniem wykonywalnym**: „STRUKTURA stanowi element programu wynikowego i może zmieniać ilość i zakresy indeksów bloku (pola) o danej nazwie w czasie wykonywania się programu wynikowego” [G 80]. Dla bloku formalnego zakresy zależą więc od wartości parametrów z chwili wykonania `STRUKTURA`.
- W podprogramie `STRUKTURA` „nie rezerwuje … nowych miejsc w pamięci, ale każe korzystać z miejsc zarezerwowanych w programie głównym. Gdyby w podprogramie trzeba było zarezerwować nowe miejsca … zamiast rozkazu `STRUKTURA` użylibyśmy rozkazu `BLOK`” [SB 65]. Nazwa na liście `STRUKTURA` „powinna wystąpić wcześniej na jednej z list zdania `BLOK` … albo też powinna być blokiem formalnym podprogramu” [G 79]. Gwiazdki w `STRUKTURA` się nie pisze [SB 65].
- ZAM-2: „Miejsce w pamięci maszyny na bloki, będące argumentami lub wynikami podprogramu, rezerwuje program główny. W podprogramie podaje się tylko strukturę tych bloków” [C1 49; W2 115].
- Interpreter: liczba elementów po `STRUKTURA` formalnej nie może przekraczać rozmiaru pola aktualnego; w ZAM-41 nie ma kontroli (zob. G 80 i 06) [wniosek].

### 4.4. Wyniki

- „Lista wyników w formule operacyjnej musi mieć takie same elementy (co do typu, rodzaju i kolejności) jak i odpowiednia lista wyników formalnych. Również długości tych list muszą być równe. Na liście wyników mogą występować tylko nazwy bloków lub nazwy zmiennych prostych.” [G 183] [pewne]
- **Bloki z listy wyników** podstawia się przez nazwę, tak jak bloki argumentów. **Zmienne proste z listy wyników** „przed wykonaniem podprogramu nie podstawia się”; zmienne proste z listy wyników w chwili startu nie mają wartości. W podprogramie można im „tylko nadawać wartości” [G 183].
- Po wykonaniu podprogramu następuje „pobranie” wartości zmiennych prostych z listy wyników formalnych i nadanie ich zmiennym z listy wyników formuły [G 183]. To jest **kopiowanie wyniku w chwili powrotu**, a nie przez referencję. Efekt: `(X, Y) = TRANS (X, 5.6789, BETA)` [W2 166 (notatki)] jest poprawne, bo argument `X` skopiowano przed wywołaniem, a wynik `X` ustawiono po. Podobnie `FSUMA(Z#:W#:Z#)` w M22 [M22 35].
- Wyniki-bloki mają ten sam charakter (typ, wymiary) co formalne; SB: „R nie może być ani całkowitą, ani nazwą bloku, bo U jest zmienną ułamkową” [SB 73].
- Przykład SB [SB 72–74]:

```
PODPROGRAM:(U,V)=TRANS(X,Y,ALFA)
U=X◊COS(ALFA) + Y◊SIN(ALFA)
V=Y◊COS(ALFA) - X◊SIN(ALFA)
WROC
...
(R,S)=TRANS(P,Q,BETA)

PODPROGRAM:(*R)=SU(*X, *Y,N)
CALKOWITE:N,I
STRUKTURA(N):R,X,Y
*)R(I)=X(I)+Y(I)
POWTORZ:I=0(1)N
WROC
...
(*T)=SU(*U, *V,2)
```

  „Wszystkie bloki … przenoszą się do podprogramu przez nazwę. Wszystkie zmienne przenoszą się przez wartość.” [SB 75] [pewne].

### 4.5. Funkcje i operacje jako argumenty

- Funkcja formalna może występować wszędzie tam, gdzie funkcja aktualna, „i oznacza obliczenie wartości funkcji aktualnej od parametrów aktualnie podstawionych lub podstawionych uprzednio przez zdanie `PODSTAW`” [G 195].
- „Nazwa formalna formuły operacyjnej może tworzyć formalne zdanie — formułę operacyjną. W trakcie wykonywania się jej, wykona się podprogram o nazwie aktualnie podstawionej z parametrami aktualnymi **ostatnio podstawionymi** (nie koniecznie w bieżącym podprogramie).” [G 195]
- Konsekwencja: argumenty „pamięta” **podprogram wołany**, nie wołający. Funkcja przekazana jako `F()` jest tylko wskazaniem na podprogram, a jej pozostałe parametry trzeba podstawić `PODSTAW`-em w miejscu, które je zna. Przykład z W2/SB:

```
PODSTAW:H(.,K)                     (SB 79–80: do H podstawiono 2. argument)
I2=CALKA(0.5,1.0,H())              (CALKA woła F(X) = H(X), z K już podstawionym)
```

  „w podprogramie CALKA funkcja `F()` występuje w rozkazie `S=S+F(X)`. A więc tutaj wywołuje się tylko pierwszy argument funkcji `H()`. Dlatego przed rozkazem … należało drugi argument funkcji `H(X,K)` wprowadzić do jej podprogramu rozkazem `PODSTAW:H(.,K)`” [SB 80].
- Przekazywanie funkcji dalej: „Podstawianie argumentów formalnych jako aktualnych odbywa się metodą bezpośredniego przenoszenia odpowiednich miejsc pamięci z jednego podprogramu do następnego” [G 356]. Przykład G [G 204–205] (formalna operacja `FF` w `F2` zastąpiona przez `F1`):

```
PODSTAW: F1 (M, B)
(L) = F2 (F1 ( ), C)
PODPROGRAM : (L1) = F2 (FF ( ), C1)
   (Z) = FF (. , . , M)
   WROC
PODPROGRAM : (Z1) = F1 (A1, A2, A3)
   WROC
```

  „wartości dwóch zmiennych aktualnych w programie głównym (M,B) przekazywane są do podprogramu F1 bezpośrednio. Następnie F1 jest podstawiane przez nazwę do podprogramu F2. W podprogramie F2 formalna formuła operacyjna FF będzie zastąpiona formułą aktualną F1 i dodatkowo w trakcie jej wykonania zostanie podstawiona wartość zmiennej aktualnej (M) do podprogramu F1. Wartość tej zmiennej jest różna od zmiennej M z programu głównego.” [G 205]. (`M` w trzecim argumencie to `M` z `F2`, nie z programu głównego, bo nazwy są lokalne.)
- Przykład całkowania z funkcją podstawioną `F2` przez nazwę i `F1` przez wartość [G 188]:

```
CALKOWITE : F1 ( ),K
A = F(A,  ., *B, F2 ( ),1.7, K, F1 (X))
```

  „funkcję `F2` podstawiono przez nazwę, funkcję `F1` podstawiono przez wartość, szósty argument formalny podprogramu `F` musi być całkowity”.
- ZAM-2: funkcje będące argumentami to „zarówno funkcje języka /z wyjątkiem MAX, MIN, MOD, ABS, SGN, DIV, SKL, ENT/ jak i funkcje określone przez podprogramy” [W2 115]; rząd operacji nie jest ograniczony: „możliwość tworzenia i korzystania z podprogramów dowolnie wysokiego rzędu” [W2 161 (notatki)]. Wynikami mogą być tylko liczby i bloki, nie operacje [W2 161–162 (notatki)].

### 4.6. Brak zmiennych globalnych; deklaracje osobno

> „W języku SAKO zakłada się, że podprogramy mogą być pisane niezależnie od siebie i od programu głównego. Stąd, wszystkie informacje dotyczące nazw (deklaracje: `CALKOWITE`, `BLOK`, `TABLICA`, `STRUKTURA`) muszą występować w każdym podprogramie i programie głównym oddzielnie. Jedynymi wspólnymi nazwami występującymi w całym programie są nazwy aktualnych funkcji języka lub podprogramów. Pozostałe nazwy występujące w różnych podprogramach lub w programie głównym, mimo że są identyczne mogą oznaczać różne pojęcia. Niezależność podprogramów jest tak dalece posunięta, że np. dla całkowitej funkcji definiowanej, mimo że jej nazwa jest wspólna dla całego programu, muszą wystąpić odpowiednie deklaracje `CALKOWITE` w tych podprogramach (ewentualnie też w programie głównym) w których została użyta. Etykiety w podprogramach i programie głównym mogą się powtarzać.” [G 193] [pewne]

Potwierdzenia: SB: „oznaczenia w podprogramie mają własne znaczenie, niezależne od oznaczeń używanych w programie głównym. Np. w naszym zadaniu X w podprogramie oznacza inną zmienną niż X w programie głównym” [SB 26]; W2: „Jedynym łącznikiem nazwowym pomiędzy programem głównym, a jego podprogramem, jest w tym przypadku nazwa FUNKCJI” [W2 70]; C1: „W tym samym rozdziale, zmienne, użyte w programie głównym i poszczególnych podprogramach są również od siebie niezależne” [C1 36]; M22: „Wszystkie nazwy występujące w podprogramie zachowują znaczenie wewnątrz tego podprogramu i nie kolidują z nazwami stosowanymi w pozostałych partiach programu” [M22 20].

Rozszerzenia ZAM-2: „deklaracja `CAŁKOWITE` traci znaczenie … w obrębie jednego rozdziału, przy przejściu z programu głównego do podprogramu, lub z jednego podprogramu do drugiego” [W2 121; C1 notatki]; **wyjątek: skala.** „Wszelkie deklaracje programu nadrzędnego (z wyjątkiem deklaracji dotyczącej skali) tracą moc w stosunku do programu podległego” [W2 163 (notatki)]; „Skala obliczeń przenosi się z programu głównego do podprogramu” [W2 70]; „Ustalona skala zachowuje swe znaczenie przy przejściu do podprogramów oraz przy przejściu z jednego rozdziału do drugiego” [W2 141]. W ZAM-41 skale nie występują.

Skutek praktyczny: jedyny kanał komunikacji to argumenty, wyniki, wartość funkcji oraz (poprzez wspólny układ pamięci rozdziałów) bloki o tych samych adresach — patrz sekcja 6.

### 4.7. Wartości formalnych między wywołaniami

- Argumenty formalne zmiennych prostych **trwają** między wywołaniami (statyczne komórki w podprogramie): zachowują wartość, jeśli nic ich nie zmienia i nie było nowego podstawienia [G 196; W2 140]. Zmiana formalnej w podprogramie nie wpływa na zmienną aktualną [G 194], ale jest „zapamiętana” w formalnej do następnego podstawienia (to wynika z przechowywania i ostrzeżenia G 204) [wniosek].
- Po `IDZ DO ROZDZIALU` powrót do rozdziału powoduje „regenerację”: „argumenty formalne podprogramu nie mają wartości, mimo że nastąpiło podstawienie w poprzednim wykonaniu danego rozdziału” [G 215].
- ZAKO / post mortem: formalnej zmiennej nieustawionej przypisywana jest „najczęściej … wartość początkowa równa 220312” (wypis podprogramu `STR`) [G 289, 291].

### 4.8. Rekurencja

G, SB, JL i W2 **nie wspominają rekurencji** ani jej nie zakazują: notatki W2 stwierdzają „w rozdziale NIE ma słowa «rekursja»”; „wielostopniowe korzystanie z podprogramów ograniczone jedynie pojemnością pamięci maszyny” [W2 161 (notatki)]. M22 ogranicza stopień do 8 [M22 22]. Poza tym:

1. **Statyczny przydział pamięci:** w wypisach post mortem każdy podprogram ma własne stałe adresy zmiennych lokalnych i formalnych; zmienne podprogramu `RAD` (`BTST 15857`, `BTM 15852`) leżą w obszarze danych obok zmiennych programu głównego, a argumenty formalne (`BETA 1305`, `ST 1307`, …) w obszarze kodu [JL 143–144]; `PDM` ma formalne pod adresami 1712…1728, a zmienne lokalne `I 6814`, `S2 6812` [G 289]; w ZAM-2 `*LOS 22`, formalne `KOT 26`, `K 28`, `U 30` obok zmiennych `PIES 950`, `R 949` [W2 211].
2. **Kod podprogramu SAS:** `PODPROGRAM: (*A,B) = F (*C,D,E())` tłumaczone jest na `F')+0 / SKO * + 11 / C)+0,+0 / D)+0,+0 / E')+0,+0 / F") A)+0,+0 / B)+0,+0`; „Dla każdego parametru formalnego rezerwuje się, niezależnie od jego typu, dwa słowa, w kolejności występowania parametrów, najpierw z listy argumentów a następnie z listy wyników.” Powrót „ma nastąpić w miejsce F"” [G 354–356]. Slot argumentów i powrotu jest **jeden na podprogram**.
3. Wartość funkcji zwracana jest w rejestrze `A` lub `A,M` [G 356].

[wniosek] W ZAM-41 i ZAM-2 wywołania nie tworzą ramek na stosie: każdy podprogram ma jedną statyczną „ramkę” (parametry + zmienne), więc **wywołanie rekurencyjne nadpisałoby parametry i adres powrotu**. Programy SAKO są zatem nierekurencyjne. Wymóg „wywołanie z podprogramu wyższego stopnia” w W2 odpowiada drzewu wywołań, nie rekurencji. Pośrednie samowywołanie przez funkcję formalną (podstawiona nazwa wołająca) jest też nie do odróżnienia od rekurencji. Pewności brak: żaden druk nie mówi „rekurencja jest zabroniona”.

---

## 5. Przypisanie wartości dla funkcji

### 5.1. ZAM-41: wartość dziesiętna `n ( ) = a` [G 207–209]

```
n ( ) = a
```

„gdzie: n jest nazwą podprogramu, w którym to zdanie występuje, a jest wyrażeniem arytmetycznym. Zdanie powyższe powoduje obliczenie wartości wyrażenia arytmetycznego a i przypisanie jej dla funkcji, w której to zdanie się znajduje. Nazwa n musi występować ale nie niesie żadnej informacji. Zdanie to może wystąpić tylko w podprogramie.” [G 207]

Dwie własności [G 207] [pewne]:

1. „Musi występować **bezpośrednio przed** zdaniem `WROC`, gdyż w przeciwnym przypadku wartość funkcji będzie nieokreślona.” (Powód mechaniczny: wartość funkcji zwracana jest w rejestrze `A` lub `A,M` [G 356] [wniosek].)
2. „Przy nadawaniu wartości nazwie funkcji **nie następuje zamiana typów** tj. wartość nadana funkcji będzie takiego samego typu jak typ wyrażenia a niezależnie od typu funkcji.”

„Nie jest błędem użycie omawianego zdania w podprogramie definiującym formułę operacyjną, gdyż wartość ta zostanie pominięta. Fakt ten może być wykorzystany przy tworzeniu uniwersalnych podprogramów, które mogą być wywoływane zarówno przez funkcję jak i przez formułę operacyjną.” [G 207] Zdanie `n ( ) = a` w programie głównym — błąd 34 [G 380].

Przykłady poprawne [G 208]:

```
1) CALKOWITE : SI()
   A = SI (X)         (tu zakłada się, że SI ma wartość typu całkowitego)
   STOP 1
  PODPROGRAM : SI (Z)
   CALKOWITE : A
   SI( ) = A + 2      (tu wyrażenie A+2 musi być całkowite)
   WROC
  KONIEC

2) CALKOWITE : A
   A = SA (X) + A     (SA jest ułamkowe)
   STOP 2
  PODPROGRAM : SA ( X)
  CALKOWITE : SA( )   (ta deklaracja na zdanie 1 nie ma wpływu)
 1)  SA( ) = A        (tu A musi być ułamkowe)
   WROC
   KONIEC
```

Komentarz w nawiasie przy `CALKOWITE : SA( )` jest niejasny (czy deklaracja „nie ma wpływu” na zdanie `SA( ) = A`, bo wynikiem rządzi typ wyrażenia). Zob. Pytania otwarte.

Przykład błędny [G 209]:

```
 CALKOWITE : SI( )
 A = SI (X)         (zakłada się, że wartość SI jest typu całkowitego)
 STOP 1
PODPROGRAM : SI (Z)
 CALKOWITE : SI ( )
 SI ( ) = 2.0       (nie nastąpi zrównanie typów stąd SI będzie miało wartość typu ułamkowego)
 WROC
1) SI ( ) = 2       (między zdaniami 1 i 3 nie może wystąpić żadne zdanie)
 Z = 5
3) WROC
 KONIEC
```

### 5.2. ZAM-41: wartość oktalna (logiczna) `n ( ) [ a` [G 210]

```
n ( ) [ a
```

`a` jest wyrażeniem logicznym; „znak `[` oznacza przypisanie wartości logicznej”. Zdanie musi stać bezpośrednio przed `WROC`, bez zamiany typów. Przykład: `A1B ( )[7.77.3 ◇ A` [G 210]. Znak `[` w kodzie M2 to `≡` w kodzie Ferrantiego (JL 71). Szczegóły wyrażeń logicznych → [04-wyrazenia.md](04-wyrazenia.md) § 5.

### 5.3. ZAM-2

- Funkcja: ostatnim wykonywanym rozkazem arytmetycznym podprogramu musi być `F( ) = . . . .` „gdzie prawa strona formuły powoduje obliczenie ostatecznej wartości funkcji” [C1 48; W2 115–116].
- Wartość bulowska: `nazwa funkcji ( ) ≡ wyrażenie bulowskie` [W2 164 (notatki); C1 notatki 4.3]. Odpowiada G `n ( ) [ a`.
- Przykład W2 [W2 70]: `WP()=(-B+PWK(B•2-4×A×C))/(2×A)` przed `WROC`. W SB: `SH() = (A - B) / 2` jako „przedostatni” rozkaz, `WROC` jako „ostatni” [SB 26].
- Podprogram bez zdania `n( ) = …`: funkcja ma wartość nieokreślona. W przykładzie J (`LOS` tylko z `WROC`) wartość `Z` to `+1.5024414063` [W2 211] [jedno źródło; zawartość rejestru po powrocie].

---

## 6. Programy wielorozdziałowe

### 6.1. Cel i budowa

> „Istnieją jednak programy napisane w języku SAKO, które nie mieszczą się w pamięci operacyjnej i należy dzielić je na części. Każda z takich części musi z kolei mieścić się w pamięci operacyjnej wraz z zarezerwowanymi miejscami dla zmiennych i bloków. Każdą z takich części będziemy nazywać rozdziałem … Formalnie, program wielorozdziałowy jest to ciąg programów rozumianych w sensie dotychczasowym, z których każdy poprzedziliśmy zdaniem `ROZDZIAL` i z każdego, z wyjątkiem ostatniego, usunęliśmy zdanie `KONIEC`. W trakcie wykonywania się programu, w pamięci operacyjnej znajduje się tylko jeden rozdział, a pozostałe znajdują się w pamięci pomocniczej (na bębnie lub na taśmie magnetycznej).” [G 211] [pewne]

W ZAM-2 rozdziały po przetłumaczeniu leżą na bębnie, a przejście „kosztuje pewną ilość czasu, dlatego też należy w miarę możności unikać przechodzenia z jednego rozdziału do drugiego” [C1 47; W2 114].

### 6.2. `ROZDZIAL`

| | ZAM-41 | ZAM-2 (W2) | ZAM-2 (C1) |
|---|---|---|---|
| postać | `ROZDZIAL [:] n` | `ROZDZIAŁ: n` | `ROZDZIAL : nazwa` |
| identyfikator | liczba całkowita bez znaku z zakresu 0–32000 | „liczba naturalna, co najwyżej pięciocyfrowa” | nazwa z liter, cyfr i spacji, pierwszy znak litera; identyfikuje 10 pierwszych znaków bez spacji (`GAUSS - SEIDEL`) |
| dwukropek | nieistotny | w przykładach z dwukropkiem | z dwukropkiem |
| pierwszy rozdział | brak `ROZDZIAL` przed pierwszym = `ROZDZIAL : 0` | nie potrzeba deklaracji ROZDZIAŁ, „o ile nie jest potrzebny powrót do tego rozdziału” | to samo |
| źródło | [G 212] | [W2 113–114] | [C1 46–47] |

Dalsze reguły ZAM-41 [G 212–214; JL 83; G 381]:

- „Każdy z rozdziałów jest niezależny i między innymi musi mieć własne podprogramy (podprogramy z innego rozdziału są niedostępne).” „W jednym programie nie mogą występować rozdziały o tych samych numerach.” [G 212]
- Podprogram użyty w dwóch rozdziałach musi być dołączony do obu: „Podprogram F jest wykorzystywany w obu rozdziałach, stąd musi być dołączony do obu rozdziałów” [G 214] (przykład: rozdziały `3` i `1`, oba z `PODPROGRAM : F (A,B)`) [G 213].
- Wszystkie deklaracje tracą znaczenie przy przejściu do następnego rozdziału (`CALKOWITE`, `BLOK`, …), jak również etykiety i nazwy podprogramów [JL 83; SB 82; G 212].
- JL: „W jednym programie może być maksymalnie 50 rozdziałów” [JL 83]. G: błąd 89 „Program zawiera więcej rozdziałów niż przewiduje translator. Słowniki liczone są jako rozdziały” [G 381]. Błąd 8: „Zdanie rozpoznane jako ROZDZIAL posiada niepoprawny parametr”; błąd 35 „Za duży parametr zdania KONIEC lub IDZ DO ROZDZIALU” [G 378, 380].
- Etykiet przed `ROZDZIAL` nie wolno pisać [G 43].
- „Pomiędzy poszczególnymi rozdziałami programu nie może występować żadna informacja z wyjątkiem komentarza” [JL 86]; „nie mogą występować żadne informacje między rozdziałami” [G 326 (Dodatek C e)].

Rozdział w ZAM-2 obejmuje „program główny wraz z odpowiadającymi mu podprogramami” i „musi mieścić się w jednym rozdziale programu” [W2 162 (notatki)]. „Rozdział składa się z programu oraz pewnej liczby podprogramów, wypisanych po programie głównym” [W2 165 (notatki)].

### 6.3. `KONIEC : n`

Pełny opis w [05-zdania.md](05-zdania.md) § 10. Tu tylko to, co dotyczy rozdziałów:

```
KONIEC [:][n]
```

- „Zdanie `KONIEC` spełnia dwie funkcje: 1. Wyznacza koniec programu, 2. Parametr zdania n informuje dodatkowo, który z rozdziałów w momencie startu programu wynikowego ma się wykonać jako pierwszy. Brak parametru n oznacza, że należy wykonywać program poczynając od początku **pierwszego rozdziału występującego w programie**.” [G 219] [pewne]
- Przykłady [G 219–220]: `ROZDZIAL : 2 … ROZDZIAL : 3 … KONIEC` → pierwszym wykonywanym rozdziałem jest 2; tekst bez `ROZDZIAL`, potem `ROZDZIAL : 1`, `ROZDZIAL : 3`, `KONIEC : 3` → pierwszym jest rozdział 3. W drugim przykładzie rozdział 0 (bezimienny, początkowy) istnieje, lecz nie jest uruchamiany [G 220].
- Pierwszy wykonywany rozdział bez `n` to pierwszy **w kolejności tekstu**, nie najmniejszy numer: `ROZDZIAL : 1 … ROZDZIAL : 25 … ROZDZIAL : 16 … KONIEC` ma pierwszy rozdział 1 [G 212]; w przykładzie z `ROZDZIAL 3`, `ROZDZIAL : 1` kolejność tekstu to 3, 1 [G 213] [wniosek: start od 3].
- ZAM-2: to samo, „lub rozdziału o nazwie «n», jeśli program kończy się deklaracją «KONIEC: n»” [W2 114, 123].
- SB: `KONIEC:1` w programie z rozdziałami 1 i 2 — „nazwę tego rozdziału, od którego ma zaczynać się liczenie” [SB 81–82].
- JL: „Liczba n /naturalna/ oznacza nazwę pierwszego rozdziału programu. Jeżeli program rozpoczął się od rozdziału zero … na końcu programu umieszczamy deklarację `KONIEC : 0`; jeżeli od `ROZDZIAL : 15` to piszemy `KONIEC: 15`” [JL 86]. (JL formułuje to jako zwyczaj, G dopuszcza dowolne `n`.)

### 6.4. `KONIEC ROZDZIALU`

W ZAM-2 deklaracja dla rozdziału tłumaczonego niezależnie od reszty programu; wypisuje się po niej dyrektywy operacyjne [W2 124]; w gramatyce [W2 189]. W ZAM-41 „zbędna i pomijana przez translator” [G 327 (Dodatek C h); JL 86] (JL listuje ją w wykazie zdań i pokazuje w przykładach [JL 69, 75]).

### 6.5. `IDZ DO ROZDZIALU`

```
IDZ DO ROZDZIALU [:] n
```

- „jest zdaniem wykonującym się i powoduje zakończenie pracy aktualnego rozdziału. Następnie sprowadzenie do pamięci operacyjnej na jego miejsce rozdziału o numerze n i rozpoczęcie wykonywania go od pierwszego zdania programu głównego.” [G 215] [pewne]
- ZAM-2: „wczytanie z pamięci bębnowej do pamięci wewnętrznej maszyny nowego rozdziału o podanym numerze, a następnie przejście do wykonania pierwszego rozkazu z nowo wczytanego rozdziału”; po wczytaniu „deklaracje-zmienne, numery i nazwy podprogramów, używane w starym rozdziale, przestają być aktualne” [W2 133]. Gramatyka ZAM-2: parametrem jest `nazwa` (zmienna) lub `całkowita` [W2 191 (def. 8)] — **ZAM-2 dopuszcza zmienną**. C1: nazwa rozdziału (tekst) [C1 notatki 61].
- ZAM-41: parametr to stała całkowita 0–32000; „Poczynając od edycji BCS(A) systemu SO141 parametrem zdania `IDZ DO ROZDZIALU` może być wyrażenie arytmetyczne o wartości całkowitej” [G 278] (po to, by móc budować biblioteki programów wielorozdziałowych o symbolicznych numerach).
- „Ponowny powrót do rozdziału, którego wykonywanie się przerwano za pomocą zdania `IDZ DO ROZDZIALU`, może nastąpić tylko przy pomocy innego zdania `IDZ DO ROZDZIALU`. A zatem tylko na jego początek. Ponowny powrót do wykonywanego poprzednio rozdziału, powoduje jego **regenerację** tzn. rozdział będzie miał postać taką jak przed pierwszym wykonaniem. W szczególnym przypadku wartości tablicy będą takie jak w programie źródłowym, mimo że np. w poprzednim wykonaniu były zmieniane. Podobnie należy uważać, że argumenty formalne podprogramu nie mają wartości, mimo że nastąpiło podstawienie w poprzednim wykonaniu danego rozdziału.” [G 215] [pewne]
- Nie ma „powrotu” z rozdziału (jak `WROC`): rozdział jest zawsze startowany od początku programu głównego. Wejście „nie tylko na początek” osiąga się przez dane przekazane i `SKOCZ WEDLUG` na początku rozdziału [G 218].
- Przykład struktury [G 216] — cykl 1 → 2 → 3 → 1:

```
 ROZDZIAL : 1      …   IDZ DO ROZDZIALU : 2
 ROZDZIAL : 2      …   IDZ DO ROZDZIALU : 3
 ROZDZIAL : 3      …   IDZ DO ROZDZIALU : 1
 KONIEC
```

### 6.6. Przekazywanie danych między rozdziałami

G wymienia dwie metody [G 215–216]:

1. Zapis danych w pamięci pomocniczej (bęben lub taśma) w rozdziale wywołującym i odczyt w wywoływanym. „Metoda ta ma wadę, gdyż należy używać pamięci pomocniczej i dokonywać zbędnych przesłań. Ponadto adres pamięci pomocniczej musi być uzgodniony między rozdziałami.” Przykłady: `PISZ NA BEBEN OD I: R` w rozdz. 2 i `CZYTAJ Z BEBNA OD I: R` w rozdz. 3 [W2 82–84]; bęben → [09-beben-tasmy.md](09-beben-tasmy.md).
2. **Wspólny układ pamięci operacyjnej.** „W każdym rozdziale translator rezerwuje miejsca dla bloków programu głównego według tego samego algorytmu i poczynając od tego samego miejsca pamięci operacyjnej. Podczas sprowadzania nowego rozdziału do pamięci, na miejsce poprzedniego, zawartość pamięci operacyjnej, poza potrzebną na rozdział, nie jest zmieniana. Stąd pisząc odpowiednio deklaracje `BLOK` w obu rozdziałach osiągamy efekt, że w nowouprowadzonym do pamięci rozdziale odpowiednie bloki posiadają już wartość.” [G 216] [pewne]

ZAM-2: „Jeżeli dwa różne rozdziały rozpoczynają się od deklaracji `BLOK`, określających analogiczne ciągi bloków o tej samej strukturze /chociaż nawet o różnych nazwach/, to wartości elementów tych bloków określone w jednym rozdziale, zachowują się przy przejściu do drugiego rozdziału. … deklaracje `BLOK` rezerwują miejsca pamięci na dane zawsze w ten sam sposób i zawartość tych miejsc nie ulega zmianie przy przejściu z jednego rozdziału do drugiego” [C1 50–51; W2 116–118 (rozdz. 0 i 1 z blokami B,C i D,E)]. SB: „na początku obu tych rozdziałów piszemy rozkaz `BLOK`, rezerwujący tę samą liczbę komórek pamięci” [SB 82]. JL: nowe nazwy bloków nie zmieniają adresów [JL 75].

Przykłady G [G 217–218] (dokładnie z druku):

```
BLOK (12) : A,B
BLOK ( 7) : C
   ...
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
BLOK (12) : A1,B1
BLOK  (7) : C1
   ...
KONIEC
```

Po przejściu z rozdziału 0 do 1 wartości `A1, B1, C1` „w momencie rozpoczęcia wykonywania się go, będą takie same jak odpowiednio wartości bloków A,B,C w momencie wykonywania zdania `IDZ DO ROZDZIALU : 1`” [G 217].

```
BLOK (12) : A,B
BLOK ( 7) : C
   ...
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
BLOK (12 ◇ 2 + 7 + 2) : K
   ...
KONIEC
```

„po przejściu do rozdziału 1 wartości zmiennych: `K, K (7), K (7+1), K (7+1+12+1)` będą takie same jak wartości: `C, C (7), B, A`” [G 217]. Z tego wynika **kolejność pamięci**: `K(0..7)` = `C`, `K(8..20)` = `B`, `K(21..33)` = `A`, czyli blok zadeklarowany później leży pod niższymi adresami; pierwszy blok jest najwyżej [wniosek z przykładu; zgodne z JL 75: „maszyna rezerwuje bloki poczynając od ostatniego miejsca pamięci operacyjnej dostępnej dla programisty”; w JL 144 adresy malejące: `R 15870, PI 15868, … BETA 15860`]. Przydział szczegółowo → [06-deklaracje-i-pamiec.md](06-deklaracje-i-pamiec.md).

Przekazanie **zmiennej prostej** przez układ bloków: `CALKOWITE : A` + `BLOK (0) : A` w rozdz. 0, `CALKOWITE : I` + `BLOK (0) : I` w rozdz. 1 — `I` ma wartość `A`: „Zmienna A otrzymała wartość 2 w rozdziale 0 przy pomocy powyższego układu deklaracji, zmienna I w rozdziale 1 będzie miała tą samą wartość.” [G 218]. Stąd wzór: dane do rozdziału przekazuje się w zmiennych deklarowanych jako `BLOK (0)` na tych samych pozycjach. Przykłady: `BLOK(0): N, KROK, GRANICA, DOKLADNOSC` w rozdz. 0, 2, 3 [W2 82–84]; `BLOK(0) : A,B,C` w rozdz. 1 i 2 [SB 81].

Zmienne proste spoza `BLOK`: ich adresy zależą od kolejności pierwszego występowania i nie są ujęte w gwarancji G [G 216 mówi tylko o „blokach programu głównego”] [wniosek: wartości niewspółdzielone są nieokreślone po przejściu].

### 6.7. Czołówka a rozdziały

W ZAM-41 przed programem stoi czołówka (zdania sterujące translatora) [G 326 (C e)]. Wypis `ZAKO` i `POST MORTEM` podaje numer „ostatnio działającego rozdziału” [G 287–291; JL 143–145]. W ZAM-2 taśma może mieć postać `<program>` lub `<program operacyjny>` z dyrektywą `L` przed każdym rozdziałem i `KONIEC ROZDZIAŁU` po nim [W2 200–201, 207]. To należy do rozdz. 10 dokumentacji.

---

## 7. Biblioteka podprogramów

Krótko; szczegóły w 10-system-translator.md i w Dodatku F/Części II G.

- Zdanie `BIBLIOTEKA [:] a` (ZAM-41) „powoduje przerwanie pobierania programu źródłowego z bieżącego wejścia translatora” i dołączenie tekstu o nazwie `a` z taśmy magnetycznej (identyfikator ≤ 8 znaków); „W bibliotece mogą znajdować się kompletne programy napisane w SAKO”; nie może wystąpić w tekście pobieranym z biblioteki [G 174]. Powrót zdaniem `PRZESTAW` lub `KONIEC` w tekście biblioteki [G 175–176]. Biblioteka źródłowa tworzona jest w systemie SMAD [G 279; 10-system-translator.md]. Podprogram SAKO można więc dołączyć jako tekst: np. po programie głównym `BIBLIOTEKA : RUKUT` [G 174 przykł.]. [wniosek: nigdzie nie podano wprost przykładu z podprogramem].
- Zdanie czołówki `BIBLIOTEKA: nt, ns [,M]` wskazuje stację i szpulę taśmy bibliotecznej [G 257].
- Funkcje języka i część standardowych podprogramów to biblioteka M-SAS: „Nazwa funkcji S, gdy wystąpi w adresie po raz pierwszy, powoduje dołączenie do rozdziału, wskazanego podprogramu” [G 349]; „Biblioteka programów i podprogramów” — makrorozkazy `SAS` wołające podprogramy (rozdz. G Dodatek F) [G 357].
- Podprogramy SAKO + SAS dla taśmy magnetycznej: `PODPROGRAM:(Z)=TM(ZO,BTM,?A,LICZ)` zawiera `JEZYK SAS` i jest „dołączany do programów w języku SAKO” [JL 61–63]. Wywołanie `(Z) = TM (ZO, BTM, * A, LICZ)`, wszystkie zmienne całkowite.
- ZAM-2: biblioteczne podprogramy `CAŁKA` i `RK` (całkowanie metodą Runge–Kutta); „Ponadto do programu dołączony jest standartowy podprogram RK, którego wyjaśnienie wykracza poza ramy tego podręcznika” [W2 78, 91–92].
- M22: osobna Biblioteka podprogramów (rozdz. 4): działania na liczbach zespolonych, funkcje elementarne, wielomiany, macierze, całkowanie, programowanie liniowe; konwencje wywołań [M22 59–60].

---

## 8. ZAM-2: różnice

### 8.1. Podprogramy

Notatki W2 rozdz. 5 (PDF 156–170) i C1 rozdz. 4 (druk 81–95) mają tylko streszczenia; poniżej zestawienie z oznaczeniem źródła.

| Zagadnienie | ZAM-41 (G) | ZAM-2 (W2/C1) | Źródło |
|---|---|---|---|
| deklaracja | `PODPROGRAM: ([w])= n ([a])` | `PODPROGRAM: (lista wyników) = nazwa (lista argumentów)`; w gramatyce nagłówek `PODPROGRAM :[(⟦[*]nazwa⟧) -]nazwa(⟦{ [*]nazwa │ nazwa }⟧)`, gdzie `-` to znak `=` zapisany grubą kreską | [W2 196; W2 wynik `pdf182-222`] |
| nawiasy przy braku argumentów | opcjonalne (`PODPROGRAM : ALARM`) [G 198] | w gramatyce nawias wydaje się wymagany [wniosek z definicji 39] | [G 198; W2 196] |
| identyfikacja nazwy | 3 znaki | 3 znaki bez spacji; spacje dozwolone w nazwie | [G 32; C1 48] |
| funkcja jako argument | wszystkie funkcje języka, z wyjątkami z Dodatku B | z wyjątkiem `MAX, MIN, MOD, ABS, SGN, (DIV, SKL,) ENT` | [G 302; C1 49; W2 115] |
| wynik funkcji logicznej | `n ( ) [ wyr. logiczne` | `n ( ) ≡ wyr. bulowskie` | [G 210; W2 164 (notatki)] |
| deklaracje w podprogramie | wszystkie lokalne | jak ZAM-41, ale **skala** przechodzi do podprogramu | [G 193; W2 163 (notatki), 141] |
| `SKALA ... PARAMETROW` | zdanie ignorowane | `SKALA DZIESIETNA/BINARNA PARAMETROW : n` przed użyciem liczb ułamkowych | [G 326–327; W2 121–122] |
| `CALKOWITE` dla funkcji | `CALKOWITE : F()` | `CAŁKOWITE : L, L1, *K2, TRY( )` | [W2 121] |
| rozdziały | numer 0–32000 | numer ≤ 99999 (W2) lub nazwa tekstowa (C1) | [G 212; W2 113; C1 46] |
| `KONIEC ROZDZIAŁU` | pomijane | konieczne przy tłumaczeniu rozdziałów niezależnie | [G 327; W2 124] |
| `IDZ DO ROZDZIALU` | stała (wyrażenie od BCS(A)) | nazwa (zmienna) lub liczba (gramatyka) | [G 215, 278; W2 191] |
| dane między rozdziałami | układ `BLOK`, bęben, taśmy | układ `BLOK`, bęben | [G 216; C1 50–51] |
| jednostka bębna | słowo krótkie | słowo długie (adresy bębnowe ZAM-2 ×2 w ZAM-41) | [G 327] |
| kody wejścia | KW6 | Ferranti | [G 326] |

### 8.2. Gramatyka W2 (definicje 1–3, 37–39) [W2 189–196]

```
1.  <program>           ::= { <ciąg rozdziałów> | <rozdział> } KONIEC [ : <całkowita> ] (KL)
2.  <ciąg rozdziałów>   ::= [ <ciąg rozdziałów> [ KONIEC ROZDZIAŁU (KL) ] ] ROZDZIAŁ : <całkowita> (KL) <rozdział>
3.  <rozdział>          ::= <ciąg zdań> <ciąg podprogramów>
37. <ciąg podprogramów> ::= [ <ciąg podprogramów> ] <podprogram>
38. <podprogram>        ::= <nagłówek podprogramu> (KL) <ciąg zdań>
39. <nagłówek podprogramu> ::= PODPROGRAM : [ ( ⟦[*]<nazwa>⟧ ) - ] <nazwa> ( ⟦ { [*]<nazwa> | <nazwa> ( ) } ⟧ )
14. <formuła operacyjna> ::= { PODSTAW : | ( ⟦[*]<nazwa>⟧ ) = } <wyrażenie funkcyjne>
15. <wyrażenie funkcyjne> ::= <nazwa> ( ⟦ { *<nazwa> | <nazwa> | <wyr. arytm.> | <pusty argument> } ⟧ )
```

(Dolna alternatywa def. 39 jest zapisana dwiema liniami `{ [*] nazwa }` i `{ nazwa }`; w druku nie widać wprost `( )` po nazwie; dopisane z opisu tekstowego.) Uwagi:
- Rozdział = ciąg zdań (program główny) + ciąg podprogramów; po podprogramach nie ma już zdań głównych [W2 189] — gramatyka kodyfikuje regułę „podprogramy po programie głównym”.
- `PODSTAW` i formuła operacyjna to wspólny nieterminal 14: jeden zapis dla obu zdań [W2 192]. Lista wyników to `[*]nazwa` (zmienna lub blok), nie wyrażenia.
- Lista argumentów: `*nazwa` (blok), `nazwa` (zmienna lub funkcja), wyrażenie arytmetyczne, „pusty argument” (def. 16; odczyt `-` niepewny, w tekście to kropka) [W2 192].
- **W gramatyce W2 nie ma zdania `WRÓĆ`** w definicji 8 (rozkaz sterujący: `SKOCZ`, `STOP`, `IDŹ DO ROZDZIAŁU`, `GDY`) [W2 190–191], a tekst opisuje `WRÓĆ` [W2 133–134]. Albo luka gramatyki, albo błąd odczytu [sprzeczność, niewyjaśniona].

### 8.3. Podstawowe różnice z Dodatku C G (cytaty dotyczące podprogramów i rozdziałów)

- „(e) Program napisany dla maszyny ZAM-41 musi być poprzedzony ciągiem zdań sterujących … i nie mogą występować żadne informacje między rozdziałami.” [G 326]
- „(g) … zdania `SKALA DZIESIETNA PARAMETROW` … straciły sens. Jednakże dla ułatwienia prac adaptacyjnych nowy translator je rozpoznaje jako zdanie poprawne i pomija — traktuje jak komentarz.” [G 326–327]
- „(h) Zdanie `KONIEC ROZDZIAŁU` jest w nowym systemie zbędne i jest przez translator pomijane.” [G 327]
- „(i) Zbiór funkcji języka został powiększony … podprogramy lub funkcje definiowane o takich samych nazwach jak nazwy funkcji języka, będą błędnie tłumaczone.” [G 327]
- „(j) Jednostką pamięci bębnowej … było jedno słowo długie … Obecnie … jedno słowo krótkie.” Stary adres bębnowy `I` na nowy: `CZYTAJ Z BEBNA OD I+I`, `PISZ NA BEBEN OD 2◊I` dla danych ułamkowych [G 327].

---

## 9. M22 (Mińsk-22) [M22 20–23, 33–35, 43–45, 59–60]

Dialekt M22 ma zupełnie inną składnię podprogramów (nie jest to `PODPROGRAM`/`WROC` G).

| Cecha | M22 | Źródło |
|---|---|---|
| definicja funkcji | nagłówek `FSH:X` (nazwa z `F` na początku, po dwukropku argumenty rozdzielone dwukropkami), potem formuła `FSH=(EXP(X)-EXP(-X))/2` (wartość przypisywana nazwie funkcji bez nawiasów) i `WROC` | [M22 20] |
| nazwa | „zaczyna się zawsze od litery F” | [M22 20] |
| kolejność | podprogram **przed** programem głównym: „jej podprogram musi być napisany wcześniej niż odwołanie do tej funkcji”; w zagnieżdżeniu `FSH`, `FCH` muszą być przed `FTGH` | [M22 21–22] |
| wywołanie | `FOBJETOSC(D1:W)`, argumenty rozdzielone dwukropkami | [M22 22–23] |
| stopnie | „Stopień podprogramu nie może przekraczać 8” | [M22 22] |
| bloki w parametrach | nazwy bloków z `#` w nagłówku (`FSUMA:A#:B#:C#`): „nie rezerwuje się miejsc dla tych bloków”; w wywołaniu `FSUMA(U#:V#:Z#)`; nazwy wyników też z `#`: „Wszystkie argumenty podprogramu, na które podstawia się wartości obliczone w tym podprogramie muszą być w nagłówku podprogramu oznaczone symbolem #” | [M22 33–35] |
| typy | charakter parametru musi się zgadzać; typ określa nazwa (całkowity/rzeczywisty); „Na parametr będący funkcją, można podstawić tylko funkcję” | [M22 34, 60] |
| `PODSTAW` | `PODSTAW FCIEZAR(0,00785:5:.)`; potem `FCIEZAR(.:.:6)`; zachowuje dwukropki, kropki końcowe i dwukropki można opuścić | [M22 43–44] |
| „podprogram wewnątrz programu” | `PODPROGRAM ET` + `ET) … WROC` jako wołanie lokalnej etykiety (odpowiednik `GOSUB`); „odwołać się … tylko rozkazem `PODPROGRAM ET`” | [M22 44–45] |
| rozdziały | brak | grep `ROZDZIAL` w M22 nie daje trafień [M22] |
| biblioteka | rozdz. 4; „Podprogramy muszą być napisane przed programem”; „Na parametr będący funkcją można podstawić tylko funkcję”; „Parametry — na które podstawia się wyniki muszą być oznaczone znakiem #” | [M22 60] |
| nazwy programu głównego | nagłówek programu `F5`, zakończenie `START F5` | [M22 20–23] |

---

## 10. Przypadki testowe

Wszystkie przykłady poniżej pochodzą z druków. Wartości liczbowe z pozycji „obliczone” to wynik idealnej arytmetyki zmiennoprzecinkowej (obliczone); maszyna da różnice w ostatnich cyfrach. Przykłady z wydrukiem maszynowym oznaczono „wydruk”.

### T1. Funkcja z dwoma `WROC` i powtarzającą się etykietą (ZAM-2) [W2 69–70]

```
K) OBLICZANIE WARTOSCI FUNKCJI
1) USTAW SKALE DZIESIETNIE: 3
   CZYTAJ: U,V,T
   Z=U+V×WP(U,V+U,T)×WP(U,V-U,T)
   LINIA
   DRUKUJ(4.3): Z
   STOP 1

   PODPROGRAM: WP(A,B,C)
   GDY A>0: NASTEPNY,INACZEJ 1
   WP()=(-B+PWK(B•2-4×A×C))/(2×A)
   WROC
1) WP()=(-B-PWK(B•2-4×A×C))/(2×A)
   WROC
   KONIEC
```

Dane: `U=1.`, `V=4.`, `T=2.25`. **Wynik:** `+4.000` [W2 70]. Sprawdzenie: `WP(1,5,2.25)=-0.5`, `WP(1,3,2.25)=-1.5`, `Z=1+4×(-0.5)×(-1.5)=4`. Testuje: nazwy lokalne (`A,B,C` vs `U,V,T`), etykieta `1)` w programie głównym i w podprogramie, wiele `WROC`, funkcja woła funkcję języka `PWK`, skala przenosi się do podprogramu.

### T2. Funkcja jako argument + `PODSTAW` (ZAM-2) [W2 75–77]

```
USTAW SKALE DZIESIETNIE: 1
SKALA DZIESIETNA PARAMETROW: 1
*1) PODSTAW : FUNKCJA(•,ALFA)
    X = PMS(1., 2., FUNKCJA(), 0.00001)
    LINIA
    DRUKUJ(10.5): ALFA, X
    POWTORZ OD 1: ALFA = 0.(0.05)1.
    STOP 1

    PODPROGRAM: PMS(A, B, F(), DOKLADNOSC)
    X = F(A)
    Y = F(B)
 1) C = (Y×A-X×B)/(Y-X)
    Z = F(C)
    GDY ABS(Z) > DOKLADNOSC: NASTEPNY, INACZEJ 3
    GDY SGN(1,Z) = SGN(1,Y): NASTEPNY, INACZEJ 2
    Y = Z
    B = C
    SKOCZ DO 1
 2) X = Z
    A = C
    SKOCZ DO 1
 3) PMS() = C
    WROC

    PODPROGRAM: FUNKCJA(X, ALFA)
    FUNKCJA() = SIN(1.570796×X)-ALFA×X
    WROC
    KONIEC
```

**Wynik (druk, początek):** `+0.00000  +2.00000`, `+0.05000  +1.93821`, `+0.10000  +1.87962`, `+0.15000  +1.82361`, `+0.20000  +1.76969`, `+0.25000  +1.71747`, `+0.30000  +1.66666`, `+0.35000  +1.61701`, …, `+0.70000  +1.28641`, `+0.75000  +1.23983`, …, `+0.95000  +1.04945`, `+1.00000  +1.00000` [W2 76–77]. Kontrola autorów: dla α=0 pierwiastek 2, dla α=1 pierwiastek 1 [W2 76]. Wiersz `+0.40000` ma w druku nieczytelną cyfrę, a `+ .15000` ma w druku spację zamiast `0`. Testuje: `F()` formalna, `PODSTAW` pozostawiający pierwszy argument pusty, a `PMS` woła `F(A)` z jednym argumentem; podprogram 2. stopnia (`PMS` → `FUNKCJA`); lokalne `X` w `PMS` i `FUNKCJA`.

### T3. Funkcjonał `CALKA` i trzy rozdziały (ZAM-2) [W2 78–85]

Program: rozdział 0 (czyta `N`, skalę, `KROK`, `GRANICA`, `DOKLADNOSC`), rozdział 2 (liczenie z `PODSTAW: CALKA(P, • , S(), DOKLADNOSC, 0)` i `R = CALKA( • , X)`, `PISZ NA BEBEN OD I: R`), rozdział 3 (drukowanie, `CZYTAJ Z BEBNA OD I: R`). Przejścia: 0 → `IDZ DO ROZDZIALU: 2` → `IDZ DO ROZDZIALU: 3` → `STOP NASTEPNY` → `IDZ DO ROZDZIALU: 0`. Dane: `N=2`, `KROK=0.1`, `GRANICA=2.`, `DOKLADNOSC=.0001`. W każdym rozdziale `CALKOWITE: N` i `BLOK(0): N, KROK, GRANICA, DOKLADNOSC` — układ współdzielony (patrz 6.6).

**Wynik (druk):**

```
TABLICOWANIE FUNKCJI SI(X) DLA X OD 0 CO  +0.1000000 DO  +2.0000000
Z DOKLADNOSCIA +0.0001000
      NR              X                       SI(X)
       1         +0.0000000              +0.0000000
       2         +0.1000000              +0.0999445
       3         +0.2000000              +0.1995561
      ...
      11         +1.0000000              +0.9460833
      ...
      21         +2.0000000              +1.6054133
```

[W2 84–85]. Testuje: argument-funkcja `S()` podstawiona z góry; kolejne wołania `R=CALKA(•,X)` z już podstawionymi A, F, EPSILON, N; zmienna `N` jest formalna w `CALKA` (`CALKOWITE: M, N, K`); nazwy `X` w programie i w `S(X)` rozłączne [W2 79: „tę samą zmienną X używamy raz jako górną granicę …, raz jako argument funkcji S (X) … dopuszczalne ze względu na niezależność symboliki”].
### T4. Operacja z blokami i funkcją formalną (ZAM-2) [W2 88–92]

Program używa `PODPROGRAM: (*Y) = RK(*X, *S, *M, F(), N, H)` i `PODPROGRAM: (*M) = PRAWE STRONY(*X, A, B, FMALE, FDUZE)`:

```
SKALA DZIESIETNA PARAMETROW: 2
USTAW SKALE DZIESIETNIE: 2
BLOK(2): X, S, M, Y
PODSTAW: PRAWE STRONY(• , 0.35, 0.012, 6.5, 2.8)
...
(*Y) = RK(*X, *S, *M, PRAWE STRONY(), 2, 0.05)
```

W `RK` formalna operacja wywoływana jest jako `(*M) = F(*X)`. `A,B,FMALE,FDUZE` są podstawione wcześniej `PODSTAW`-em, a w wywołaniu `F(*X)` podstawia się tylko pierwszy argument. Testuje: blok jako wynik, funkcja formalna z pozostałymi parametrami z `PODSTAW`, `STRUKTURA(2): M, X` w podprogramie. [W2 90–92]. Liczbowych wyników nie opracowano (PDF 92+).

### T5. Wypis J z `LOS` — brak konwersji i nieokreślona wartość funkcji (ZAM-2) [W2 211]

```
L1*4P
    ROZDZIAL:6
    USTAW SKALE DZIESIETNIE:1
    SKALA DZIESIETNA PARAMETROW:1
1)BLOK(4):PIES
    CALKOWITE:R
    R=6
    W=3.8
    PIES(0)=6.88
    Z=LOS(*PIES,R,W)
    STOP 1
    PODPROGRAM:LOS(*KOT,K,U)
    WROC
    KONIEC:6
```

Wypis dyrektywy `J`: `*LOS 22`, `KOT 26`, `K 28` (`6` całk., `+0.0000000028` ułam.), `U 30` (`+3.7999999998`), `PIES 950 +6.8799999999`, `R 949 6`, `W 946 +3.7999999998`, `Z 944 +1.5024414063`. Pokazuje m.in., że `Z` po wywołaniu bez przypisania wartości funkcji ma wartość przypadkową (zawartość rejestru) oraz że formalne mają własne adresy.

### T6. Funkcje definiowane (ZAM-41, SB) [SB 24–28]

```
PODPROGRAM : SH(X)
A = EXP(X)
B = EXP(-X)
SH() = (A - B) / 2
WROC
KONIEC:O
```

Program główny: `X = 0.2`, `FI = 1.5`, `Y = SIN(X - FI)◊SH(X - FI)+COS(2◊X)◊(SH(2xFI))*2`, `DRUKUJ (3.7) : Y`. Obliczone: `Y ≈ 94.0722` (obliczone). Testuje: funkcja 1-argumentowa, zmienne lokalne `A`, `B`, nazwa `SH` krótsza niż 3 znaki. Wersja z `SH`, `CH`, `TH` (`TH() = SH(X)/CH(X)`) i `x=0.5`: `Y=SIN(X)◊SH(2◊X)+TG(X)◊TH(3◊X)+COS(X)◊CH(4◊X)`, obliczone `≈ 4.3595` [SB 27–28].

### T7. Funkcja wielu zmiennych i nazwy parametrów (ZAM-41, SB) [SB 29–30]

`A=DLUGOSC(X,Y,U,V)` z danymi `(0,1)`, `(3,2)`, `(5,-1)`: `S=A+B+C`; obliczone: `3.1623+3.6056+5.3852=12.1530` (obliczone). Podprogram: `DLUGOSC () = PWK ((X-U)*2 + (Y-V)* 2` (w druku brak `)`; wersja na SB 29 ma `(Y-X)`; prawidłowa jest wersja z `(Y-V)`).

### T8. Bloki formalne i `STRUKTURA` (ZAM-41, SB) [SB 64–67]

```
PODPROGRAM : ILOCZYN (*U, *V)
CALKOWITE : I
STRUKTURA (2) : U,V
S=0
 *) S = S + U(I)◊V(I)
POWTORZ : I=0(1)2
ILOCZYN ( ) = S
WROC
```

Program: `BLOK (2) : A,B`, `CZYTAJ: *A, *B`, `P = ILOCZYN(*A, *B)`, `Q = ILOCZYN(*A, *A)`, `R = ILOCZYN(*B, *B)`, `C = P/PWK (Q◊R)`, `DRUKUJ (4.6) : C`. Dane: `-1. 2.5 -0.76 *` i `10. 8.1 -3.01 *`. Obliczone: `C ≈ 0.339071` (obliczone; brak wydruku w SB). Test na ten sam blok jako dwa argumenty (`ILOCZYN(*A,*A)`).

### T9. Funkcja całkowita (ZAM-41, SB) [SB 70–71]

```
CALKOWITE:N,M,C,SILNIA
CZYTAJ:N,M
C=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))
DRUKUJ(10):C
STOP NASTEPNY
PODPROGRAM;SILNIA(K)
CAŁKOWITE:SILNIA,K,I,J
*)GDY I=0:NASTEPNY,INACZEJ 1
J=1
SKOCZ DO 2
1)J=J◊I
2)POWTORZ:I=0(1)K
SILNIA()=J
WROC
KONIEC:O
```

Dane `10`, `3` → obliczone `C = 120` (obliczone; SB nie pokazuje wydruku). Uwaga: podprogram jest zapisany tak, jak w druku, nie jest dobrą implementacją silni (pętla `POWTORZ` jest dołączona do etykiety 2); traktować jako test składni, a nie semantyki. `CALKOWITE : SILNIA` w obu jednostkach: „nazwa podprogramu, zarówno w programie głównym, jak i w podprogramie musi występować na liście … `CALKOWITE`” [SB 70].

### T10. Wyniki wielu zmiennych i wyniki blokowe (ZAM-41, SB) [SB 72–74]

`(R,S)=TRANS(P,Q,BETA)`; `(*T)=SU(*U, *V,2)`; `(*R)=SU(*T, *W,2)` (z podprogramem `SU` z sekcji 4.4). `(*T)=SU(*U,*V,1+1)` (wyrażenie jako argument); błędne: `(*T)=SU(*U,*V,2.0)`, `(*T)=SU(*U,*V,6/3)`; poprawne: `(*T)=SU(*U,*V,ENT(6/3))` [SB 75–76].

### T11. Funkcja jako argument (ZAM-41, SB) [SB 78–80]

```
CZYTAJ:K
I1=CALKA(0.0,1.0,G())
PODSTAW:H(.,K)
I2=CALKA(0.5,1.0,H())
...
PODPROGRAM:CALKA(A,B,F())
DX=(B-A)/8
S=0
*)S=S+F(X)
POWTORZ:X=A(DX)B
CALKA()=(B-A)◊S/9
WROC
PODPROGRAM:G(X)
G()=PWK(1-X*3)
WROC
PODPROGRAM:H(X, K)
H()=PWK(1-K◊SIN(X)*2)
WROC
KONIEC:O
0.5
```

Dane `K=0.5`. Obliczone (z 9 punktami `X=A..B` co `DX`): `I1 ≈ 0.789349`, `I2 ≈ 0.437258` (obliczone). Uwaga: liczba iteracji `POWTORZ: X=A(DX)B` zależy od zaokrągleń — zob. [05-zdania.md](05-zdania.md) § 6.

### T12. Wydruk maszynowy podprogramu `RAD` (ZAM-41, JL) [JL 143–145]

Program (zapis w małych literach):

```
rozdzial:123
calkowite:alfa,beta,gama
blok(0):r,pi,obw,fi,luk
blok(0):alfa,beta,gama
...
1)fi=luk/r
(alfa,beta,gama)=rad(fi)
drukuj(10.2):luk
drukuj(10):alfa,beta,gama
linia
powtorz od 1:luk=0.(1.)obw
stop 100
podprogram:(st,min,sek)=rad(beta)
calkowite:st,min,sek
btst=(180/3.141592654)◊beta
st=ent(btst)
btm=(btst-st)◊60
min=ent(btm)
sek=ent((btm-min)◊60+0.5)
wroc
koniec:123
```

Dane: `R=2.5`. **Wydruk** (kolumny `LUK[M]`, `STOPNIE`, `MINUTY`, `SEKUNDY`): `+0.00 0 0 0`, `+1.00 22 55 6`, `+2.00 45 50 12`, `+3.00 68 45 18`, …, `+11.00 252 6 5`, `+12.00 275 1 11`, …, `+16.00 366 41 35`. Post mortem: `R 15870 +2.500`, `PI 15868 +3.142`, `FI 15864 +6.400`, `LUK 15862 +1.600E+1`, `ALFA 15861 366`, `BETA 15860 41`, `GAMA 15859 35`; `PODPROGRAM *RAD`: `BETA 1305 26214 6710886 +6.400`, `ST 1307 366 366`, `MIN 1309 41 41`, `SEK 1311 35 35`, `BTST 15857 +3.667E+2`, `BTM 15852 +4.158E+1` [JL 144]. Testuje: wynik 3 zmiennych całkowitych, nazwy formalnych (`beta`) kolidujące z nazwą w programie głównym (`beta` całkowita), nazwa `min` jako zmienna, lokalne `btst`, `btm`, obcięcie `ent`. Ostatnia pętla: `luk = 16` przy `obw = 15.71` — wykonano 17 przebiegów (`0.(1.)obw` z `obw=15.7`).

### T13. Przekazywanie danych przez bloki (ZAM-41) [G 217–218]

Zob. 6.6. Test: po `IDZ DO ROZDZIALU : 1` z rozdziału `BLOK (12): A,B; BLOK (7): C` wartości blokowe są widoczne w `BLOK (12): A1,B1; BLOK (7): C1`; w przykładzie z jednym `BLOK (12◇2+7+2): K` oczekiwane równości `K=C`, `K(7)=C(7)`, `K(8)=B`, `K(21)=A`. Test zmiennej prostej: `CALKOWITE: A; BLOK(0): A; A=2; IDZ DO ROZDZIALU : 1` oraz `CALKOWITE: I; BLOK(0): I; SKOCZ WEDLUG I : 1A, 1C, 1D` → wykona się etykieta `1D` [G 218].

### T14. Pierwszy wykonywany rozdział [G 219–220]

- `ROZDZIAL : 2 … ROZDZIAL : 3 … KONIEC` → start w 2.
- `… ROZDZIAL : 1 … ROZDZIAL : 3 … KONIEC : 3` → start w 3.
- `KONIEC` i `KONIEC 0` w programie jednorozdziałowym → start od początku.

### T15. Efekt uboczny funkcji na blok [G 202]

```
B (1) = 3
1) A = B (1) + F (*B) + B (1)
PODPROGRAM : F (* B1)
    B1 (1) = 2
    WROC
```

„pierwszy składnik sumy (B (1)) ma wartość 3, ale trzeci składnik (B (1)) ma wartość równą 2”. Ponieważ `F` w druku nie ustawia wartości funkcji, wartość `A` z druku nie wynika; test dotyczy tylko kolejności odczytów.

### T16. Zerowanie bloku o zadanym rozmiarze [G 206]

Patrz 4.2 (pole). Oczekiwanie: wszystkie `N` elementów `A` ustawione na 0; `( )= F(*A, 7 ◇ 4)` zeruje blok 7×4, a `( )= F(*B, 7 ◇ 4 ◇ 2)` zeruje 56 elementów.

### T17. Błędne programy (translator/uruchomienie powinien zareagować) [G 186, 188, 197–199, 209]

Wszystkie przykłady „błędne” z sekcji 2.1, 3.2, 3.4, 5.1 oraz G 197–198 (spadanie z programu głównego, brak `WROC`, etykieta `4)` poza programem głównym). Błędy translacji: 32 (`WROC` w programie głównym), 34 (`F()=` w programie głównym), 37, 76, 98, 101, 8, 35, 89 [G 378–382].

---

## 11. Wskazówki dla implementacji

1. **Jednostki kompilacji.** Program = ciąg rozdziałów; rozdział = program główny + podprogramy (po głównym) [G 193, 211; W2 189]. Każda jednostka ma własne tablice nazw, etykiet i deklaracji. Dwie jednostki o tej samej nazwie podprogramu w różnych rozdziałach są niezależne (mogą mieć różne definicje) [G 212].
2. **Rozpoznawanie nazw.** Nazwy funkcji/podprogramów: 3 pierwsze znaki. Nazwy zmiennych/bloków: 4. Brak słów zastrzeżonych [G 32]. W translatorze rozstrzygać kolizje z funkcjami języka (błąd 101).
3. **Model wywołań: ramki statyczne, nie stos** [wniosek]. Dowody w 4.8: każdy podprogram ma jedną ramkę (formalne + lokalne) o stałych adresach. Zalecenie: dla wierności użyć ramki statycznej per podprogram (per rozdział), czyli jeden zestaw komórek parametrów i jeden adres powrotu. Wywołanie rekurencyjne → zgłosić błąd lub nieokreślone zachowanie; programy źródłowe z druków są nierekurencyjne. Jeżeli ktoś zrobi stos ramek, programy z druków będą działać tak samo, o ile nie zależą od zachowania nieudokumentowanego (np. pozostałości formalnych po poprzednim wywołaniu).
4. **Argumenty formalne trwają.** Przechowuj parę (podprogram, nr argumentu) → wartość / wskaźnik do bloku / wskaźnik do funkcji (z jej parametrami). Formuła operacyjna i `PODSTAW` aktualizują tylko niepuste (nie-kropkowe) pozycje. Zmiana formalnej w podprogramie pozostaje do następnego podstawienia [G 195–196, 204; W2 140].
5. **Kolejność wywołania:** (a) oblicz argumenty-wyrażenia od lewej do prawej; (b) wpisz do formalnych; (c) bloki z listy wyników podstaw przez nazwę; (d) zmiennym prostym z listy wyników zostaw „brak wartości”; (e) wykonaj; (f) po `WROC` skopiuj wyniki proste do zmiennych aktualnych [G 181–183].
6. **Bloki:** referencja do początku pola aktualnego. Wymiary ustalane przez wykonanie `STRUKTURA` w podprogramie, z wartościami parametrów formalnych z chwili wykonania [G 194; G 80]. Przechowuj blok jako wycinek wspólnej pamięci (po to, by `IDZ DO ROZDZIALU` zachowało układ — p. 8).
7. **Funkcje formalne:** wskaźnik do podprogramu (nazwa). Wołanie `FF(args)` używa **parametrów zapamiętanych w aktualnym podprogramie** i dostarcza podane niepuste. Przypadki: nazwa funkcji standardowej (`SIN()`) lub definiowanej [G 195, 204–205].
8. **Typy:** każda zmienna ma typ (całkowity / ułamkowy). Zgodność parametrów nie jest sprawdzana w ZAM-41 [G 181]. Interpreter może (a) kontrolować typy i zatrzymywać program z komunikatem, albo (b) reprodukować efekt bitowy (jak W2 211). Proponuję (a) w trybie ścisłym, a zachowanie (b) tylko w emulatorze. Wartość funkcji zachowuje typ wyrażenia z `n ( ) = a` [G 207].
9. **`n ( ) = a` i `WROC`.** Zapisuj wartość funkcji do „rejestru wyniku”; po `WROC` przekaż do wyrażenia wołającego; wywołanie przez formułę operacyjną odrzuca wartość [G 207]. Brak `n ( ) =` przed `WROC` → wartość nieokreślona (zalecany błąd).
10. **Rozdziały:** reprezentuj pamięć jako jeden płaski obraz słów. `IDZ DO ROZDZIALU` ładuje obraz kodu i danych inicjalnych (tablice, wartości stałych) nowego rozdziału, a **nie dotyka** obszarów pamięci, w których leżą bloki programu głównego (przydzielane wg tego samego algorytmu od tego samego adresu) [G 216]. Kolejność przydziału bloków: pierwszy zadeklarowany najwyżej, kolejne niżej (z przykładu K) [wniosek]. Po powrocie do wcześniej wykonywanego rozdziału: regeneracja kodu, tablic i brak wartości formalnych [G 215].
11. **Pierwszy rozdział:** `KONIEC : n` jeśli podano `n`, inaczej pierwszy w kolejności tekstu; rozdział 0 to początek tekstu przed pierwszym `ROZDZIAL` (jeśli istnieje).
12. **Niedookreślone, do rozstrzygnięcia przez projektanta:** spadanie z końca programu głównego do podprogramu; `WROC` w stanie bez wywołania; wywołanie podprogramu niezdefiniowanego w rozdziale; zmienne proste przy zmianie rozdziału.
13. **Dialekty.** ZAM-2: `KONIEC ROZDZIAŁU`, nazwy rozdziałów (C1), zmienna jako parametr `IDŹ DO ROZDZIAŁU` (gramatyka W2), skale przechodzące do podprogramów, funkcja logiczna `n( ) ≡`. M22: składnia osobna (sekcja 9), prawdopodobnie osobny parser.

---

## 12. Pytania otwarte

1. **Rekurencja** (4.8): brak wprost zakazu ani zezwolenia; z modelu statycznego wynika, że nie działa [wniosek]. Czy translator wykrywał samowywołanie? G tego nie mówi.
2. **Pole poza blokiem** (G 206): `( )= F(*B, 7◇4◇2)` przekazuje 56 elementów, a `BLOK (6,3): A,B` ma po 28. Czy „pole” obejmuje także sąsiedni blok (przy rozmieszczeniu w dół, `B` i nad nim `A`)? [wniosek, niepotwierdzone].
3. **Typ wartości funkcji w przykładzie 2 [G 208]:** komentarz „(ta deklaracja na zdanie 1 nie ma wpływu)” przy `CALKOWITE : SA( )` w podprogramie. Interpretacja: wartość ma typ wyrażenia z `SA( ) = A`, a deklaracja w podprogramie nie wpływa na wynik; typ „widziany” przez program wołający zależy tylko od jego deklaracji. Przykład jest oznaczony jako poprawny, więc ułamkowe `SA` dla programu głównego i `CALKOWITE: SA()` w podprogramie nie kolidują [G 208] [jedno źródło, niepewne].
4. **Znaczenie zdania „Nazwa n musi występować ale nie niesie żadnej informacji”** [G 207]: czy translator akceptuje dowolną nazwę lewą w `n ( ) = a`, czy tylko nazwę bieżącego podprogramu (G mówi „nazwą podprogramu, w którym to zdanie występuje”)?
5. **Pusta lista wyników:** forma `PODPROGRAM: = F (...)` w G 203 (bez `( )`), podczas gdy formuła wywołująca wymaga `( )` [G 184]. Czy akceptować obie w nagłówku? [wniosek: tak].
6. **Dwukropek po `PODPROGRAM`:** opcjonalny? [G 198: `PODPROGRAM AL1 (...)`; SB 70: `PODPROGRAM;SILNIA(K)`; SB 79: `PODPROGRAM:CALKA(A;B,F())`.] Podejrzenie błędów druku.
7. **Zachowanie przy niezgodności liczby argumentów:** G: formalna funkcja nie musi mieć tej samej liczby argumentów co aktualna [G 182]; zbyt dużo argumentów w formule to błąd [G 186]. Co z zbyt małą liczbą (są kropki zamiast)? Nie sprawdzane w czasie wykonania [G 181].
8. **Wartości formalnych przed pierwszym podstawieniem:** `220312` (G 289) w wypisie post mortem podprogramu `STR`; brak definicji, czy to wartość początkowa translatora; tylko „najczęściej”.
9. **Zmienne proste a zmiana rozdziału:** poza blokami programu głównego nie ma gwarancji [G 216]; czy `CALKOWITE`/proste przydzielane są w tym samym miejscu, nie wiadomo. Zob. 06.
10. **`WRÓĆ` w gramatyce W2** (def. 8): nieobecny [W2 190–191] — luka druku czy odczytu [sprzeczność].
11. **Brak pełnego opracowania** W2 rozdz. 5 (PDF 156–171) i C1 rozdz. 4 (druk 81–95); w notatkach: pętla w `WIELOMIAN` (`I =(N -1)0`), `Y` vs `X` w `S = S×Y + A(I)`, `C = SIN` vs `COS` w `TRANS` [W2 163–164 (notatki)]; `G =` vs `G( ) =` w `CALKA`/`G` [W2 170 (notatki)]. Do sprawdzenia na obrazach stron.
12. **Maksymalna liczba parametrów, liczba poziomów wywołań (ZAM-41), limit 8 stopni w M22** — w ZAM-41 i ZAM-2 brak (W2: „ograniczona jedynie pojemnością pamięci” [W2 161 (notatki)]; JL: ≤ 50 rozdziałów [JL 83]).
13. **Sposób przechodzenia wyników `CALKOWITE`/ułamkowych** przy argumencie typu `BLOK (0)` przekazanym jako zmienna prosta (G 185) — czy `A` (wartość) dla bloku jednoelementowego bierze element `A(0)`? G mówi „bloki jednoelementowe można podstawiać przez wartość lub przez nazwę” [G 185]; elementu w nawiasach nie pokazano (`A(0)` vs `A`). Zob. G 195: dla bloku formalnego listę indeksów trzeba pisać nawet gdy wszystkie są zero.
14. **Wyrażenie arytmetyczne jako parametr `IDZ DO ROZDZIALU` w ZAM-41**: dopiero od edycji BCS(A) [G 278]; dla wcześniejszych edycji — tylko stałe. Który wariant dla testów?
15. **Biblioteka SAKO a podprogramy:** czy podprogram dołączany `BIBLIOTEKA : n` musi mieć własne `KONIEC`/`PRZESTAW`, kiedy `KONIEC` z biblioteki kończy dołączanie [G 175] — do uzgodnienia z 10-system-translator.md.
