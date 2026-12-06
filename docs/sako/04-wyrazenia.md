# 04. Wyrażenia

Rozdział opisuje **wyrażenia arytmetyczne** (składniki, działania, priorytety, nawiasy, funkcje standardowe), **wyrażenia logiczne** (zwane w ZAM-2 bulowskimi) oraz **relacje** używane w zdaniach `GDY` jako wyrażenia warunkowe. Samego zdania przypisania, `GDY` jako zdania sterującego, `CALKOWITE`, `BLOK` i `PODPROGRAM` tu nie opisujemy, to osobne rozdziały. Reprezentację liczb, typy, zaokrąglanie przy zmianie typu i nadmiar opisuje [03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md); tu tylko krótkie odsyłacze „(→ 03)”.

**Źródła główne.**

- ZAM-41: G (Gliwice) PDF 44–58 (wyrażenia arytmetyczne), 85–88 (`GDY`), 140–151 (wyrażenia logiczne), 298–324 (Dodatek B, funkcje), 379–380 i 386–390 (Dodatki G i H, błędy); SB PDF 15–25, 44–45; JL PDF 28–31, 66–67, 80–83.
- ZAM-2: C1 PDF 21–26 (algebra bulowska), 38–45 (funkcje, wyrażenia); W2 PDF 98, 103–110, 134–139 (opis), W2 PDF 192–195 (gramatyka, definicje 27–36); FA PDF 14–16.
- M22: M22 PDF 16–19, 24 (krótko, w §9).

Konwencje oznaczeń (`[pewne]`, `[wniosek]` itd.) i skróty źródeł jak w [../README.md](README.md) i [../zrodla.md](zrodla.md). Przykłady przepisano ze źródeł. Konwencja typów z G: nazwy zaczynające się od I, J, K, L oznaczają zmienne całkowite, od A–D ułamkowe, o ile nie powiedziano inaczej [G 46].

---

## 1. Wyrażenia arytmetyczne: składniki i działania

### 1.1. Składniki (pierwotne wyrażenia arytmetyczne)

ZAM-41. G definiuje **pierwotne wyrażenie arytmetyczne** jako „dowolny z następujących elementów języka: stałą dziesiętną, zmienną, funkcję, wyrażenie arytmetyczne zamknięte w nawiasy okrągłe” [G 44]. `[pewne]`

| Składnik | Uwagi | Źródło |
|---|---|---|
| stała dziesiętna | całkowita (bez kropki) albo ułamkowa (z kropką lub z `E`); **bez znaku** | [G 44, 47] |
| zmienna prosta | wartość = bieżąca zawartość komórki | [G 45] |
| zmienna indeksowana lub element tablicy | `NAZWA(i1, i2, ...)`; indeksy to wyrażenia arytmetyczne całkowite | [G 38, 45] |
| funkcja (języka lub definiowana) | `NAZWA(arg, ...)` | [G 39–41, 45] |
| `( wyrażenie )` | wartość i typ jak wyrażenie bez zewnętrznych nawiasów | [G 45–46] |

Stała ze znakiem **nie jest** pierwotnym wyrażeniem: G podaje błędny przykład `-2` z komentarzem „liczba ze znakiem nie jest stałą w sensie definicji liczby dziesiętnej, to jest wyrażenie arytmetyczne”, oraz `1A` (to może być etykieta) i `77.77.00.12` („to może być stała oktalna, w wyrażeniach mogą występować tylko stałe dziesiętne”) [G 47]. `[pewne]` Poprawne pierwotne to m.in. `123`, `1.23`, `A`, `I1`, `B(I,7+J)`, `I(2,7)`, `SIN(X)`, `(2)`, `(-2)`, `(A+SIN(X◊B))` [G 47].

Wartość zmiennej indeksowanej: najpierw oblicza się każdy indeks, potem względne położenie elementu w bloku (wzór (1) z G 36–37), potem odczytuje element [G 45]. Wartość funkcji: obliczenie argumentów (wyrażenia są liczone i podstawiane przez wartość, nazwy bloków i funkcji przez nazwę), potem wykonanie podprogramu definiującego [G 45]. `[pewne]`

ZAM-2. Definicja rekurencyjna (C1 PDF 41, W2 PDF 106) obejmuje te same składniki: „Zmienna bądź liczba jest wyrażeniem”, `(A)`, `G(A,B,..,Z)` dla bloku (indeksy są wyrażeniami całkowitymi, ich liczba równa liczbie indeksów) i `F(A,B,..,Z)` dla funkcji [C1 41; W2 106]. `[pewne]` Przykłady z druku: `A + 1`, `A + ALFA/X15 + . 7321`, `GAMMA - D3 (A + B, 9.81)`, `A (3, B (4, J), ENT (C + D)) + S`, `SIGMA/B + SIGMA * .33 + 1` [C1 40; W2 105]. Uwaga: w C1/W2 przykłady zawierają `LOG(...)`, którego nie ma w tablicy 2 funkcji [C1 40; W2 105] (→ §4, pytanie otwarte 9).

### 1.2. Znaki działań w drukach

| Działanie | G (ZAM-41) | SB | JL | C1 / W2 / FA (ZAM-2) | M22 |
|---|---|---|---|---|---|
| dodawanie | `+` | `+` | `+` | `+` | `+` |
| odejmowanie | `-` | `-` | `-` | `-` (w FA długa kreska `—`) | `-` |
| mnożenie | `◊` | `◊` | `◊` (kod M-2) lub `x` (kod Ferrantiego) | `×` (C1, FA), `x` (W2) | `.` (u góry: `A.X.X`), w opisie też `•` |
| dzielenie | `/` | `/` | `/` | `/` | `/` |
| potęgowanie | `*` | `*` | `*` (w druku „✱”, zaciemniona gwiazdka) | `*` | brak operatora (funkcja `FPOTADOB`) |

Źródła: [G 48; SB 17; JL 66–67; C1 40–41; W2 105–106; FA 15, 17; M22 17, 63].

- G podaje tabelę: `*` potęgowanie, `◊` mnożenie, `/` dzielenie, `-` odejmowanie, `+` dodawanie [G 48]. `[pewne]`
- SB: „+ dodawanie, - odejmowanie, ◊ mnożenie, / dzielenie, * potęgowanie” [SB 17]. `[pewne]`
- JL tłumaczy dwa warianty mnożenia: „◊ mnożenie w kodzie M-2”, „x mnożenie w kodzie Ferrantiego” [JL 66]. W przykładach JL pisze `x` i `◊` zamiennie (`2 x Z/ (W - H) ◊ (Z - 15A*3)`) [JL 82]. `[pewne]` Ta sama zmienność kodu dotyczy znaków relacji (§6) i formuły bulowskiej (§5).
- C1 i W2 stwierdzają, że znak mnożenia jest istotny: „Znak × dla mnożenia jest istotny. Nie można go zastępować znakiem · lub pomijać” [C1 43; W2 109]. `[pewne]`
- **Romb `◇`.** W G w czterech miejscach (na trzech stronach) występuje „mały pusty romb” `◇`: `F(*A, 7 ◇ 4)` i `F(*B, 7 ◇ 4 ◇ 2)` [G 206], `A1B ( )[7.77.3 ◇ A` [G 210] i `BLOK (12 ◇ 2 + 7 + 2) : K` [G 217]. Druk nie objaśnia go w tych miejscach. We wszystkich czterech miejscach pasuje on jako wariant druku znaku `◊`: `7◊4`, `7◊4◊2` i `12◊2+7+2` to zwykłe wyrażenia arytmetyczne (liczba słów pola, wymiar bloku), a `7.77.3 ◇ A` to iloczyn logiczny stałej oktalnej i zmiennej (§5). `[wniosek]` Można by też widzieć „separator wymiarów”, ale druk nie podaje takiej reguły (pytanie otwarte 1).

### 1.3. Minus (i plus) jednoargumentowy

- **G:** „Wreszcie dowolne z wyżej zdefiniowanych wielkości lub każde z nich poprzedzone znakiem plus lub minus będziemy nazywać wyrażeniem arytmetycznym. Wartość i typ wyrażenia ze znakiem plus są takie same jak wartość i typ wyrażenia bez znaku. Typ wyrażenia poprzedzonego znakiem minus jest taki sam jak i typ wyrażenia bez znaku a wartość brana jest ze znakiem przeciwnym.” Przykłady wyrażeń: `- 2 - 4`, `+ 7 + 2`, `- SIN (X) ◊ 2 / PI` [G 57]. Znak jest więc **poza hierarchią pięciu działań**: nie jest argumentem potęgi, czynnikiem, dzielnikiem, odjemnikiem ani składnikiem. Stąd błędne: `A * - 3.0`, `2 ◊ - 3`, `A / - B` („należy napisać: A / (-B)”), `- 2 - 3` w roli różnicy („to jest wyrażenie; powinno być: (-2) -3”) [G 51–53, 55–56]. `[pewne]`
- **SB:** tabela „Źle / Dobrze”: `5 + -7` / `5 + (-7)`, `5 ◊ -7` / `5 ◊ (-7)`, `(2 - 7) 5` / `(2 - 7) ◊ 5`, `2 * -3` / `2 * (-3)` [SB 18]. `[pewne]`
- **C1:** „Jeśli A jest wyrażeniem nie rozpoczynającym się od znaku + lub - , wówczas -A jest również wyrażeniem”; podobnie „A + B ... B nie rozpoczyna się od znaku + lub -”. Nie są wyrażeniami `A + / B`, `A + -4.5678`, `A * * C`, `(A + B)C` [C1 41]. `[pewne]`
- **W2:** to samo, ale reguła 3 brzmi „-A, +A” (czyli plus jednoargumentowy jest jawnie dozwolony; w C1 tylko `-A`) [W2 106]. `[pewne]` (drobna różnica C1/W2)
- **W2, gramatyka** (def. 27, §2.1): `<wyr.arytm.> ::= [[<wyr.arytm.>] {+ | -}] <iloraz>` — jedyne miejsce, w którym znak jednoargumentowy może stać, to **początek całego wyrażenia (także w nawiasach)** i dotyczy on pierwszego ilorazu [W2 194; obraz p194].

Wniosek praktyczny: znak jednoargumentowy wolno pisać tylko na początku wyrażenia lub wyrażenia w nawiasach (po `(`, po `=`, po przecinku listy argumentów). W każdym innym miejscu musi stać w nawiasach: `(-B)`. `[pewne]` (zgodne G, SB, C1, W2).

Niejednoznaczne jest **wiązanie** znaku względem następnego `+`/`-` (czy `-2-4` to `(-2)-4`, czy `-(2-4)`); zob. §2.4 i pytanie otwarte 2.

---

## 2. Priorytety i łączność

### 2.1. Listy „mocy działań” dosłownie

**G (ZAM-41)** nie ma listy „mocy”; hierarchia wynika z budowy definicji: **potęga** = pierwotne `*` pierwotne `*` ...; **czynnik** = pierwotne lub potęga; **iloczyn** = czynniki połączone `◊`; **iloraz** = (czynnik lub iloczyn) połączone `/`; **różnica** = (pierwotne, potęga, iloczyn lub iloraz) połączone `-`; **suma** = (jedno z pojęć objętych r_i oraz różnica) połączone `+`; **wyrażenie arytmetyczne** = dowolne z tych pojęć, ewentualnie ze znakiem [G 48–57]. Kolejność pojęć w druku to kolejność priorytetu: potęga, iloczyn, iloraz, różnica, suma [G 48, 51, 53, 55, 56]. Spis treści G wymienia je w tej samej kolejności: potęga, iloczyn, iloraz, różnica, suma [G 7]. Dosłownie w obrębie każdego pojęcia:

> „p_1 * p_2 * p_3 ... Powyższe zapisy są odpowiednio równoważne zapisom: p_1 * p_2; (p_1 * p_2) * p_3; ((p_1 * p_2) * p_3) * p_4” [G 48]

> „c_1 ◊ c_2 ◊ c_3 ... (c_1 ◊ c_2) ◊ c_3” [G 51]; „d_1 / d_2 / d_3 ... (d_1 / d_2) / d_3” [G 53]; „r_1 - r_2 - r_3 ... (r_1 - r_2) - r_3” [G 55]; „s_1 + s_2 + s_3 ... (s_1 + s_2) + s_3” [G 56].

Łączność jest więc **lewostronna** dla wszystkich pięciu działań, także dla potęgi. `[pewne]`

Przykłady G ilustrujące priorytety (dosłownie):

```
G ◊ H/F          (jest równoważne (G ◊ H) / F; najpierw liczymy dzielną tj. iloczyn)   [G 54]
A ◊ B/C ◊ D      (tj. (A ◊ B) / (C ◊ D) = AxB/CxD)                                   [G 54]
7 - 3 + 8 - 4    (najpierw liczy się różnice tj. (7 - 3) + (8 - 4))                    [G 57]
I * 3 ◊ 6 * I    (oznacza liczbę całkowitą równą I^3 x 6^I ; najpierw liczy się
                  wartość czynników będących potęgami)                                  [G 52]
2 ◊ A * B * 3    (tj 2(A^B)^3 ; A * B * 3 jest czynnikiem)                              [G 52]
A * B * 2        (tj. (A^B)^2)                                                          [G 50]
```

Druk ma tu `G ◊ H/F` i `7 - 3 + 8 - 4` [G 54, 57]. W `A ◊ B/C ◊ D` **iloraz ma niższy priorytet niż iloczyn**, nawet gdy stoi między dwoma iloczynami: `A ◊ B / C ◊ D` nie jest `((A◊B)/C)◊D`. `[pewne]` (to najważniejsza „pułapka” względem C/Pascala.)

Zauważ: wg G **suma jest najniższa, a różnica wyższa**. `7 - 3 + 8 - 4` liczy się jako `(7-3) + (8-4)`, a nie lewostronnie `((7-3)+8)-4`. W arytmetyce dokładnej to ten sam wynik, ale w arytmetyce ze skończonym zakresem i zaokrągleniem może być różnica (nadmiar pośredni), zob. §2.4. `[wniosek]` co do znaczenia praktycznego.

**SB §5.** „Kolejność wykonywania działań jest zgodna z ogólnie przyjętymi zasadami, a tam gdzie trzeba, zapewniona jest przez wprowadzenie nawiasów (tylko okrągłych, stosowanych tyle razy, ile tego wymaga zadanie)” [SB 17]. SB nie podaje listy mocy. `[pewne]` (jedyna reguła). Przykład z SB: `Y= ((3◊0.5*2-4.27)◊0.127)◊(7+3.21)/(457*(-0.35))` — wzór `[(3·0,5² − 4,27)·0,127](7+3,21)/457^(−0,35)` [SB 15, 17] (nawiasy w druku PDF 15 nie bilansują się, PDF 17 ma wersję z `(-0.35)`).

**JL §8.2.9.** Dosłownie [JL 82]:

```
W autokodzie SAKO przyjmuje się następującą kolejność działań wg tzw.mocy:
1. obliczanie wartości funkcji i wartości zmiennych indeksowanych
2. potęgowanie  *
3. mnożenie     ◊   /lub "x" w kodzie Ferrantiego/
   dzielenie    /
4. odejmowanie  -
   dodawanie    +
```

„Z dwu działań wykonuje się najpierw to, które jest zamknięte w większej ilości nawiasów. Jeżeli więcej niż jedno działanie jest zamknięte w jednakowej ilości nawiasów, to wykonuje się najpierw to, wewnątrz którego jest działanie największej mocy. W przypadku gdy i moc działań wewnątrz jest równa to obliczenie wykonuje się w kolejności od lewej do prawej.” Przykłady: `A/B - Z` (najpierw `A/B`, później `- Z`), `A x B/W` (najpierw `A x B`, później `/W`) [JL 82]. `[pewne]`

> **[sprzeczność] G / JL.** W JL mnożenie i dzielenie mają **tę samą** moc (punkt 3) i odejmowanie z dodawaniem tę samą (punkt 4), wykonywane „od lewej do prawej”. W G dzielenie jest niższe niż mnożenie, a dodawanie niższe niż odejmowanie. Różnicę widać w `A ◊ B/C ◊ D`: G daje `(A◊B)/(C◊D)`, JL (lewostronnie) `((A◊B)/C)◊D`. Własny przykład JL `A x B/W` nie rozstrzyga (oba odczyty zgadzają się). JL jest podręcznikiem szkoleniowym, a G opisem formalnym tego samego translatora ZAM-41, więc dla implementacji należy przyjąć G `[wniosek]`.

**ZAM-2: C1 PDF 41–42 i W2 PDF 107.** Dosłownie [C1 41–42; W2 107]:

```
W SAKO przyjmujemy następującą listę mocy działań:
1. Obliczanie wartości funkcji i wartości zmiennych indeksowanych.
2. Wykonywanie działań * /potęgowanie/.
3. Wykonywanie działań × (W2: x).
4. Wykonywanie działań /.
5. Wykonywanie działań -.
6. Wykonywanie działań +.
Działaniem o większej mocy nazywać będziemy działanie, stojące na podanej liście pod mniejszym numerem.
```

„Z dwu działań wykonuje się najpierw to, które jest zamknięte w większej ilości nawiasów. W przypadku równej ilości nawiasów wykonuje się najpierw działanie o większej mocy. Działania o równej mocy zamknięte w jednakowej ilości nawiasów wykonuje się kolejno od lewej do prawej strony wyrażenia arytmetycznego.” [C1 42; W2 107] `[pewne]`

**FA** (ZAM-2, książka Fiałkowskiego): „W SAKO przyjmuje się następujący priorytet wykonywania działań: Na wstępie obliczane są wartości funkcji i zmiennych indeksowanych. Następnie wykonywane jest potęgowanie, mnożenie, dzielenie, odejmowanie, dodawanie. [...] działania zamknięte w większej ilości nawiasów wykonywane są wcześniej” [FA 16]. `[pewne]`

**W2, gramatyka (def. 27–31)** [W2 194–195]:

```
27.<wyraż.arytm.>   ::= [[<wyr. arytm.>] { + | - }] <iloraz>
28.<iloraz>         ::= [<iloraz> /] <iloczyn>
29.<iloczyn>        ::= [<iloczyn> x] <potęga>
30.<potęga>         ::= [<potęga> *] <proste wyraż. arytm.>
31.<proste wyraż. arytm.> ::= <całkowita> | <ułamkowa> | <zmienna> | <wyrażenie funkcyjne> | <wyrażenie arytmetyczne>
32.<zmienna>        ::= <nazwa> [( ⟦<wyr. arytm.>⟧ )]
```

(przy gwiazdce w def. 30 odczyt niepewny; obraz p194 potwierdza `*`. W def. 31 nawiasy okrągłe wokół ostatniej alternatywy nie są w druku widoczne, ale konieczność nawiasów wynika z tekstu §5 [W2 105–108]; `[wniosek]`.)

Gramatyka W2 jest zgodna z G co do kolejności `*` > `x` > `/`. Różni się tym, że `+` i `-` leżą **na jednym poziomie**, lewostronnie (`<wyr.arytm.> ::= [<wyr.arytm.> {+|-}] <iloraz>`), a znak jednoargumentowy stoi tylko na początku. `[pewne]`

**M22** (dialekt Mińsk-22): „Kolejność działań wskazują nawiasy okrągłe. Najpierw wykonuje się obliczenia wartości wyrażeń zawartych w największej liczbie nawiasów. W obrębie jednego nawiasu najpierw wykonuje się mnożenie liczb, potem dzielenie, a następnie dodawanie i odejmowanie, w kolejności napisania.” [M22 17] — brak potęgowania jako działania; dodawanie i odejmowanie na jednym poziomie, od lewej. `[pewne]`

### 2.2. Tabela porównawcza

Poziom 1 = najsilniejszy. Wszystkie wpisy dotyczą działań dwuargumentowych.

| Poziom | G ZAM-41 [G 48–57] | JL ZAM-41 [JL 82] | SB ZAM-41 [SB 17] | C1 / W2 / FA ZAM-2 [C1 41–42; W2 107; FA 16] | W2 gramatyka [W2 194] | M22 [M22 17] |
|---|---|---|---|---|---|---|
| 0 | pierwotne: stała, zmienna, funkcja, `( )` | funkcje i zm. indeksowane (poz. 1) | — | funkcje i zm. indeksowane (poz. 1) | `proste wyr.` | — |
| 1 | `*` | `*` | „ogólnie przyjęte zasady” | `*` | `*` | — (brak) |
| 2 | `◊` | `◊` = `/` | | `×` | `x` | `.` |
| 3 | `/` | | | `/` | `/` | `/` |
| 4 | `-` | `-` = `+` | | `-` | `+` = `-` | `+` = `-` |
| 5 | `+` | | | `+` | | |
| łączność | lewostronna, na każdym poziomie | lewostronna wewnątrz poziomu | — | lewostronna | lewostronna | „w kolejności napisania” |
| nawiasy | „więcej nawiasów — wcześniej” (G 58, uwaga 2, „niezbyt ściśle”) | dosłownie jako reguła | tylko okrągłe | dosłownie jako reguła | — | „największa liczba nawiasów” |
| minus jedn. | wyrażenie ze znakiem (§1.3) | `-A` w przykładach | `(-7)` obowiązkowo | `-A` rekurencyjnie | początek całości | — |

### 2.3. Reguła „im więcej nawiasów, tym wcześniej”

Formuła występuje **dosłownie** w C1, W2, JL, FA oraz w G i M22:

- G: „Niezbyt ściśle można powiedzieć, że w wyrażeniach obliczane są najpierw wyrażenia zawarte w większej ilości nawiasów; przy równej ilości nawiasów obliczane są najpierw wartości wyrażeń prostych a następnie działania według kolejności: potęgowanie, mnożenie, dzielenie, odejmowanie, dodawanie. Gdy występuje ciąg działań identycznych to wykonuje się je kolejno od lewej do prawej.” [G 58, uwaga 2]
- C1, W2: „Z dwu działań wykonuje się najpierw to, które jest zamknięte w większej ilości nawiasów” [C1 42; W2 107]. JL tak samo [JL 82]. FA: „działania zamknięte w większej ilości nawiasów wykonywane są wcześniej” [FA 16]. M22: „najpierw wykonuje się obliczenia wartości wyrażeń zawartych w największej liczbie nawiasów” [M22 17].

W G jest to wyraźnie **uwaga popularyzatorska** („niezbyt ściśle”), a ścisłą definicją są pojęcia potęga/iloczyn/…; w C1/W2/JL jest to **reguła definicyjna** razem z listą mocy. W implementacji różnica nie jest widoczna, o ile parser rozumie nawiasy w zwykły sposób (§9). Czytana dosłownie („z dwu działań najpierw to w większej liczbie nawiasów”) reguła daje te same wartości, co zwykły parser z priorytetami i nawiasami; żadne źródło nie podaje przypadku, w którym by się różniły. `[wniosek]`

Przykład ze złożonym zagnieżdżeniem z JL (kolejność obliczania, dosłownie): `((Z*H - (W*Y - ZK)) - D (J,X)*(PB x DE (K,4)))` — „kolejność: D (J,X) — określenie elementu zbioru D; DE(K,4) — określenie elementu zbioru DE; W\*Y — potęgowanie; (W\*Y - ZK) itd.” [JL 82]. Przykład `(AW/H) x ((H - Z) + X)`: „najpierw ((H-Z) + X) później (AW/H)” [JL 82] (`AW` jest tu jedną zmienną).

### 2.4. Dwie szczególne kwestie

**(a) Wiązanie znaku jednoargumentowego: różnica dialektów.**

- **ZAM-41 (G).** Znak obejmuje **całe** wyrażenie, które po nim następuje. W G wyrażenie ze znakiem jest pojęciem najwyższego poziomu: „dowolne z wyżej zdefiniowanych wielkości [także suma i różnica] lub każde z nich poprzedzone znakiem plus lub minus będziemy nazywać wyrażeniem arytmetycznym … wartość brana jest ze znakiem przeciwnym” [G 57]. Wyrażenie ze znakiem nie może być składnikiem, odjemną ani czynnikiem, więc `- 2 - 3` da się rozebrać tylko jako `-(2 - 3)`. G mówi to wprost na liście błędnych różnic: „`- 2 - 3` (to jest wyrażenie; powinno być: (-2) -3)” [G 56]. Kto chce odjąć 3 od −2, musi napisać nawias. Konsekwencje: `-2-3` = `-(2-3)` = 1, a `-A+B` = `-(A+B)`. `[jedno źródło]`: G mówi to wprost, a nic w dialekcie ZAM-41 temu nie przeczy.
- **ZAM-2 (W2, gramatyka).** Definicja 27 wiąże znak z **pierwszym ilorazem**: `-2-4` = `(-2)-4` = −6, `-A/B` = `-(A/B)` [W2 194]. C1 41 jest dwuznaczne, bo dopuszcza oba rozbiory. `[jedno źródło]`
- **Przykład SB.** `X1 = (-B - PWK(DELTA)) / (2◊A)` [SB 22] niczego nie rozstrzyga. Przy odczycie G daje `(-B + √Δ)/2A`, czyli drugi pierwiastek równania; drugi wzór programu daje wtedy pierwszy. Program jest poprawny przy obu odczytach, zamieniają się tylko X1 z X2. Wyników SB nie drukuje.
- **Implementacja.** Wiązanie znaku zależy od dialektu: w trybie ZAM-41 tak jak w G, w trybie ZAM-2 tak jak w W2. Zob. pytanie otwarte 2.

**(b) Wynik, gdy `-` i `+` mają różne poziomy (G, JL, C1, W2 mocy) a gramatyka W2 ma jeden poziom.** `a - b + c` jest w G `(a-b) + c` (jedyne grupowanie przy dwóch składnikach), natomiast `a + b - c` to w G `a + (b - c)` (różnica `b - c` jako składnik sumy!), a w W2 gramatyce `(a+b)-c`. Różnica wartości występuje tylko przy nadmiarze/podmiarze lub utracie dokładności (zaokrąglenia przy skali ZAM-2). `[wniosek]` Zob. §10.

---

## 3. Nawiasy, indeksy, zagnieżdżanie, ograniczenia

- **Nawiasy.** Tylko okrągłe: „(tylko okrągłych, stosowanych tyle razy, ile tego wymaga zadanie)” [SB 17]. Nawiasy mają trzy role: kolejność działań, argumenty funkcji, indeksy zmiennych [C1 40; W2 106; JL 81]. „Nadmierna ilość nawiasów nie jest błędem” [G 58]; „Para dodatkowych nawiasów, nie koniecznych dla jednoznacznego odczytania wyrażenia, nie stanowi błędnego zapisu” [C1 43; W2 109]. `[pewne]`
- **Nawiasy zbędne wg JL?** JL pisze „Zbędne nawiasy /przy zgodnej ilości skierowań w przeciwne strony/ czynią zapisu błędnym” [JL 83]. Zdanie jest sprzeczne z G, C1, W2 („nie stanowi błędnego zapisu”) i prawdopodobnie jest zniekształcone w druku/skanie (pierwotny sens: zbędne nawiasy otwierające i zamykające w niezgodnej liczbie to błąd). `[sprzeczność]` JL 83 vs G 58, C1 43, W2 109; implementacja powinna przyjąć regułę G/C1/W2.
- **Bilans nawiasów.** „Pospolitym błędem początkujących programistów jest umieszczanie niejednakowej liczby nawiasów zwróconych w lewą i prawą stronę” [JL 83]. Translator zgłasza błąd 39 „Brak nawiasu zamykającego w wyrażeniu arytmetycznym lub logicznym” [G 380; SB 96; JL 162]. `[pewne]` W SB przykłady z niezbilansowanymi nawiasami to błędy druku, nie reguła (SB 15, 30).
- **Między argumentami i znakami.** „Między argumentami muszą występować zawsze znaki działań. Między znakami działań muszą występować nawiasy lub argumenty.” [G 58, uwaga 3]. Mnożenia nie wolno pomijać: błędne `2 A`, `(A+B) (A-B)`, `AB` („jest zmienną AB, a nie iloczynem A x B”) [G 53]; `(2 - 7) 5` [SB 18]; `(A + B)C` [C1 41]; JL: `K W` bez znaku to jedna zmienna `KW` [JL 82]. `[pewne]` Mimo to JL w przykładach „poprawnych” pisze `15Z`, `15A*3` [JL 82]; jest to niezgodne z G/C1 (stała przed zmienną bez znaku działania) i uznane jest za niedbałość skryby. `[wniosek]`
- **Indeksy.** Indeksem jest dowolne wyrażenie arytmetyczne całkowite; indeksy oddziela przecinek; liczba użytych indeksów nie większa niż zadeklarowana; indeks nie może być ułamkowy ani ujemny (`A(1.3)`, `A(1-7)` błędne) [G 38]. Gdy wszystkie indeksy są zerami, wolno pisać samą nazwę bloku (`C` = `C(0,0,0)`), o ile nie jest to blok formalny podprogramu [G 38]. ZAM-2: indeksy to „liczby całkowite nieujemne, zmienne proste/indeksowane o wartościach całkowitych nieujemnych, wyrażenia arytmetyczne o takich wartościach” [W2 102; C1 37]. Wyrażenia mogą być zagnieżdżone w indeksach: `A (3, B (4, J), ENT (C + D)) + S` [C1 40; W2 105]; G `B(I,7+J)` [G 47].
- **Zagnieżdżanie funkcji.** Argument funkcji może być wyrażeniem, a więc także funkcją: `NAZWA(NAZWA(5))`, `DROGA(DROGA)` jako poprawne [G 40]; `X+SIN(2.X+COS(2.X))`, `SIN(SIN(X))` w M22 [M22 19]. `[pewne]`
- **Ograniczenia ilościowe.** Źródła **nie podają** maksymalnej głębokości nawiasów ani liczby poziomów zagnieżdżenia funkcji. Długość ograniczona jest pośrednio: zdanie przypisujące arytmetyczne zajmuje jeden wiersz (G dzieli zdania na jednowierszowe, takie z listą parametrów przenoszoną „,-” oraz wielowierszowe [G 19]; zdanie przypisujące nie ma wzmianki o przenoszeniu, więc jest jednowierszowe `[wniosek]`), a wiersz może mieć najwyżej **120 znaków istotnych** (spacje i inne znaki nieistotne nie liczą się) [G 17]. W ZAM-2: „Formuła arytmetyczna nie może zajmować więcej, niż jeden wiersz formularza” [W2 137]. Liczba argumentów `MAX`/`MIN` „ograniczona jest tylko długością wiersza” [G 302]. `[pewne]` co do wiersza; głębokość nawiasów `[nieznane]` (pytanie otwarte 4).
- **Nazwy w wyrażeniach.** Zmienna: 4 pierwsze znaki identyfikujące (`WARIACJA` = `WARIANCJA`), funkcja definiowana i funkcja języka 3 [G 32, 40; SB 22, 25; C1 36–40]. Nazwa zmiennej nie może pokrywać się z nazwą funkcji standardowej (`COS`) [SB 22]; nazwa funkcji definiowanej nie może zaczynać się tak jak funkcja języka [G 40; C1 40; W2 105]; translator zgłasza błąd 101 „Nazwa podprogramu jest identyczna z nazwą funkcji języka” [G 382]. `[pewne]`

---

## 4. Funkcje standardowe (funkcje języka)

Funkcja języka „różni się od funkcji definiowanej tym, że posiada z góry określoną nazwę, typ, ilości i typy argumentów oraz posiada napisany i automatycznie dołączany do programu, podprogram obliczający jej wartość” [G 40]. Argumenty podaje się w nawiasach, oddzielone przecinkami [C1 39; W2 105; G 39]. Argument jest w ogólności wyrażeniem arytmetycznym dowolnego typu; całkowity jest „automatycznie zamieniany na ułamkowy” tam, gdzie funkcja wymaga ułamkowego [G 298–301]. Funkcje trzyznakowe: identyfikujące są 3 pierwsze znaki nazwy (bez spacji), więc `SINUS` = `SIN` i nie wolno tak nazwać funkcji definiowanej [G 40; C1 39; SB 24–25]. Wszystkie nazwy funkcji języka mają 2–3 litery; dwuznakowe `LN`, `TG`.

### 4.1. Lista nazw w dialektach

| Funkcja | G (Dodatek B) | JL (tab. PDF 80) | SB §7 | C1 (Tablica 2) | W2 (Tablica 2) | FA | M22 |
|---|---|---|---|---|---|---|---|
| sinus | `SIN` | `SIN` | `SIN` | `SIN` | `SIN` | `SIN` | `SIN` |
| cosinus | `COS` | `COS` | `COS` | `COS` | `COS` | `COS` | `COS` |
| tangens | `TG` | `TG` | `TG` | **`TNG`** | `TG` | **`TNG`** | brak |
| arcus sinus / cosinus / tangens | `ASN` `ACS` `ATG` | te same | te same | te same | te same | te same | tylko `ARCTG` |
| arcus (kąt z dwóch współrzędnych) | `ARC(X,Y)` | `ARC(X,Y)` | brak | `ARC(X,Y)` | `ARC(X,Y)` | `ARC(X,Y)` | brak |
| pierwiastek kwadratowy / sześcienny | `PWK` `PWS` | te same | te same | te same | te same | te same | `PWK` |
| logarytm naturalny | `LN` | `LN` | `LN` | `LN` | `LN` | `LN` | **`LOG`** |
| eksponent | `EXP` | `EXP` | `EXP` | `EXP` | `EXP` | `EXP` | `EXP` |
| `MAX(X,Y,...,Z)`, `MIN(...)` | tak | tak | brak (tylko `MAX` w przypisie o nazwach zastrzeżonych) | tak | tak | tak | brak |
| `MOD(X,Y)` | tak | tak | tak | tak | tak | tak | brak |
| `DIV(X,Y)` | tak | tak | tak | **brak** | tak | brak | brak |
| `SGN(X,Y)` | tak | tak | brak | tak | tak | tak | brak |
| `ABS(X)` | tak | tak | tak | tak | tak | tak | tak |
| `ENT(X)` | tak | tak | tak | tak | tak | tak | brak |
| `SKL(•)` skala | błąd (nie ma sensu) [G 326] | brak | brak | brak | tak | brak | brak |
| `SUM(I,N,W)`, `ILN(I,N,W)` | tak | tak | tylko jako nazwy zastrzeżone | brak | brak | brak | brak |
| `CHR BTM ADR ELM DOL ODL SEL CCC CZD DRD DOD ODD MND DZD IKD IDK` | tak (G) | `DOL ODL SEL` | `SEL`, `DOL`, `ODL` jako nazwy zastrzeżone | brak | brak | brak | brak |

Źródła: [G 298–324 (spis na PDF 323–324); JL 80–81; SB 21, 25; C1 39; W2 104; FA 15; M22 19–20].

Liczby: Dodatek B w G opisuje **36 funkcji** (spis ma 34 wiersze na PDF 323 i dwa na PDF 324: `IKD`, `IDK`) [G 323–324]. Dodatek B wspomina też `ABD` [G 314], której nie ma w spisie ani w opisach `[jedno źródło]`. G Dodatek C punkt i) stwierdza: „nowe funkcje (Dodatek B) → konflikt nazw z funkcjami/podprogramami definiowanymi przez użytkownika” w programach przenoszonych z ZAM-2 [G 327].

`[sprzeczność]` **`TG` czy `TNG`.** ZAM-41 (G, JL, SB) i W2 piszą `TG`; C1 i FA piszą `TNG` [C1 38–39; W2 103–104; FA 15]. W samym W2 przykład `TNG (X)` stoi na PDF 103, a tablica z `TG` na PDF 104. Z samych źródeł nie wynika, który zapis rozpoznawał translator ZAM-2. Dla ZAM-41 pewne jest `TG`.

`[sprzeczność]` **`LOG` czy `LN`.** C1/W2 mają w przykładach wyrażeń `LOG(SIN (X + Y) / PWK (Z)` i `X1 = ALFA + LOG ( SIN (X))`, choć tablica zna tylko `LN` [C1 40; W2 105, 137]. Prawdopodobnie błąd autorów (przykłady „ilustracyjne”). `[wniosek]` M22 ma `LOG` jako logarytm naturalny („Ln_e x”) [M22 20].

### 4.2. ZAM-41: argumenty, dziedziny, wyniki, błędy

Dane z Dodatku B [G 298–306] i błędów wykonania Dodatku H [G 386–390]. Typ funkcji: „ułamkowa” oznacza wynik ułamkowy. Argument całkowity jest zamieniany na ułamkowy dla funkcji matematycznych.

| Funkcja | Wynik | Argumenty | Dziedzina i uwagi | Błędy wykonania (Dodatek H) |
|---|---|---|---|---|
| `SIN(X)` | ułamkowy | 1, wyrażenie, radiany [SB 21; JL 81] | | `AS` — argument nie jest liczbą ułamkową (nieznormalizowany, np. zmienna bez wartości) |
| `COS(X)` | ułamkowy | 1 | realizowana przez `SIN`, więc „niszczy argument poprzednio podstawiony do funkcji `SIN`” [G 298] | `CA` — argument nie jest liczbą ułamkową, wartość nieokreślona; `AC` także dla nieznormalizowanego argumentu |
| `TG(X)` | ułamkowy | 1 | `SIN(X)/COS(X)`; niszczy argumenty `SIN` i `COS`; może wystąpić nadmiar zmiennoprzecinkowy [G 299] | `TG` — cosinus = 0, wartość 0; `AT` — argument `TG`/`ATG` nieułamkowy |
| `ASN(X)` | ułamkowy | 1 | `|X| ≤ 1` [G 299] | `AN` — argument nie jest ułamkowy; `AC` — poza przedziałem |
| `ACS(X)` | ułamkowy | 1 | `π/2 − ASN(X)`, `|X| ≤ 1`; zmienia argument podstawiony do `ASN` [G 299] | `AC`, `AU` |
| `ATG(X)` | ułamkowy | 1 | | `AT` |
| `PWK(X)` | ułamkowy | 1 | „określona dla dowolnej wartości argumentu” i liczona jako `w = sgn X · √|X|` [G 300] | `AP` — argument nie jest liczbą ułamkową (nieznormalizowany) |
| `PWS(X)` | ułamkowy | 1 | | `AV` — argument nieułamkowy |
| `LN(X)` | ułamkowy | 1 | `X > 0` [G 301] | `LN` — argument ujemny lub 0, **wartość funkcji = wartość argumentu**; `AL` — argument nieułamkowy (wartość nieokreślona) |
| `EXP(X)` | ułamkowy | 1 | wynik musi mieścić się w zakresie ułamkowych [G 301] | `EX` — przekroczenie zakresu, **wartość = argument**; `AX` — argument nieułamkowy |
| `ARC(X,Y)` | ułamkowy | 2, całkowite → ułamkowe | kąt (miara łukowa) między osią x a półprostą przez (X,Y); `0 ≤ ARC < 2π`; `ARC(0,0)` nieokreślona [G 301–302] | `AR` — oba argumenty zero, wartość 0; `AA`; `PA` (pkt 2) — argument nieułamkowy |
| `MAX(X,Y,...,Z)` | całkowita, jeśli **wszystkie** argumenty całkowite, inaczej ułamkowa | dowolnie wiele (ogranicza tylko długość wiersza), mieszane typy | tylko przez wartość, nie przez `PODSTAW` [G 302] | |
| `MIN(...)` | j.w. | j.w. | j.w. [G 302–303] | |
| `MOD(X,Y)` | całkowita | 2, całkowite | reszta z dzielenia | `Y = 0`: „zapalany” wskaźnik nadmiaru, wartość 0 [G 303] |
| `DIV(X,Y)` | całkowita | 2, całkowite | część całkowita ilorazu `X/Y`; `DIV(10,4) = 2` [G 41] | `Y = 0`: nadmiar, wartość 0 [G 303] |
| `SGN(X,Y)` | typ pierwszego argumentu | 2, dowolne typy | `w = |X| × sgn Y` [G 304] | |
| `ABS(X)` | typ argumentu | 1 | | |
| `ENT(X)` | całkowita | 1, ułamkowy | „część całkowita ... (bez zaokrąglenia)”; możliwy nadmiar całkowity (wartość nieokreślona) [G 304] | nadmiar stałoprzecinkowy |
| `SUM(I,N,W)` | typ trzeciego arg. | 3: `I` zmienna prosta całkowita (kontrolująca), `N` całkowite, `W` wyrażenie (całkowite lub ułamkowe) | `Σ w_i`, `i = N ... 0`; odpowiada `SUM = 0; *) SUM = SUM + W(I); POWTORZ : I = N(-1)0` [G 305] | |
| `ILN(I,N,W)` | j.w. | j.w. | iloczyn `Π w_i`, `i = N ... 0` [G 306]; w opisie kodu druk ma `ILN = 0` jako inicjalizację, co dałoby zawsze 0, więc to błąd druku (powinno być 1) `[wniosek]` | |

`SUM`/`ILN`: zmienna kontrolująca musi być różna od zmiennych kontrolnych funkcji `SUM`/`ILN`, zdań `POWTORZ` oraz prawej strony zdania przypisującego wielokrotnie, które ją obejmują [G 305–306]. `[pewne]` (efekt uboczny: zmienna `I` jest zmieniana, zob. §7).

Pozostałe funkcje Dodatku B nie są funkcjami arytmetycznymi we właściwym sensie (są wywołaniami usług systemu), ale wolno ich używać w wyrażeniach: `CHR(n)`, `BTM(n)` (taśmy magnetyczne, `n` 0–7) [G 307]; `ADR(X)` — adres, dozwolone tylko dodawanie i odejmowanie stałej (błędne `ADR(Z)/2`, `ADR(Z)◊ADR(A)`, `345678 - ADR(Z)`, `ADR(A) - ADR(B)`) [G 308–309]; `ELM(X)` — liczba elementów bloku [G 309]; `DOL(n,*A)`, `SEL(n)`, `ODL(n)` — urządzenia symboliczne 0–31 [G 309–312]; `CCC(·)` — czytanie liczby całkowitej [G 313]; `CZD DRD DOD ODD MND DZD IKD IDK` — arytmetyka dwuprecyzyjna: liczba to 4 kolejne słowa, 25 cyfr dziesiętnych [G 314–322]. Szczegóły to osobne rozdziały (wejście/wyjście, pamięć).

Komunikaty `AS`, `AP` itd. („Argument funkcji ... nie jest liczbą ułamkową, prawdopodobnie wartość argumentu nie została określona”) wskazują, że „nieznormalizowany argument” to najczęściej **zmienna bez wartości** (słowo, które nie jest znormalizowaną liczbą ułamkową); analogicznie błąd `PC` przy drukowaniu: „Liczba drukowana nie jest ułamkowa, prawdopodobnie zmienna drukowana nie otrzymała wartości” [G 387, 389]. `[wniosek]` Sygnalizacja: „dwie litery określające rodzaj błędu, poprzedzone ciągiem kilkudziesięciu gwiazdek” na bieżącym wyjściu; program liczy dalej albo się zatrzymuje, zależnie od błędu [G 386].

### 4.3. ZAM-2 (C1 Tablica 2, W2 Tablica 2)

- **C1** [C1 39]: `SIN COS TNG ASN ACS ATG ARC(X,Y) PWK PWS LN EXP MAX(X,Y,...,Z) MIN MOD(X,Y) SGN(X,Y) ABS ENT` (17). Opisy: `ARC` — „kąt, leżący w ćwiartce kątowej wyznaczonej przez znak X i znak Y, którego tangens jest równy Y/X”; `MOD` — „resztę powstałą z dzielenia X przez Y /tylko dla całkowitych A i B/”; `SGN(X,Y)` — „liczbę |X| · sgn Y”; `ENT` — „część całkowitą liczby X”.
- **W2** [W2 104]: te same, z `TG` i dodatkowo `DIV(X,Y)` („część całkowitą ilorazu X/Y /tylko dla całkowitych X i Y/”) oraz `SKL (•)` („liczbę całkowitą, będącą aktualnie przyjętą skalę binarną”); `ENT` „w sensie SAKO” (19 funkcji).
- **FA** [FA 15]: lista jak C1 (z `TNG`, bez `DIV`).
- Inne funkcje wprowadza się „jako funkcje definiowane rozkazem PODPROGRAM” [C1 39; W2 103].
- „Sześć ostatnich funkcji, podanych w tablicy 2 można używać jedynie w wyrażeniach arytmetycznych” (C1: `MAX MIN MOD SGN ABS ENT`); „Osiem ostatnich funkcji ... można używać jedynie dla oznaczenia wartości funkcji” (W2: dodatkowo `DIV`, `SKL`). Przykład: `A = CAŁKA(A,B,ABS( ),EPSILON)` — źle; `A = CAŁKA(A,B+ABS(c),SIN( ),0.01)` — dobrze [C1 40; W2 105]. Sens: te funkcje nie mogą być podstawiane **przez nazwę** (jako argument funkcyjny `F( )`). `[pewne]` (zgodne z G 302: „funkcja może być podstawiona tylko przez wartość”).
- Typy wyniku, dziedziny i błędy ZAM-2 poza `A*B` (§4.5) nie są w C1/W2 opisane dla poszczególnych funkcji. `[nieznane]`

### 4.4. SB, JL, M22

- **SB** [SB 21]: tabela `SIN COS TG ASN ACS ATG` (radiany), `PWK PWS`, `LN`, `EXP` („Ekseponent = e^x”), `ABS`, `ENT` („Część całkowita”), `DIV(N,M)` i `MOD(N,M)` („dwu liczb całkowitych”). Przypis: nazwy zastrzeżone to `SIN, COS, TG, ASN, ACS, ATG, PWK, PWS, LN, EXP, ABS, ENT, DIV, MOD, SUM, ILN, DOL, ODL, SEL, MAX` [SB 24]. `[pewne]` (SB nie wymienia `MIN`, `ARC`, `SGN`; w druku „SEL/SIL” słabo czytelne [SB 24 uwaga]).
- **JL** [JL 80–81]: 23 wiersze: `SIN COS TG ASN ACS ATG ARC(X,Y) PWK PWS LN EXP MAX MIN MOD SGN ABS ENT DIV SEL DOL ODL SUM ILN`. Przykłady: `A = sin (B)` (radiany), `A = - 5; Z = ABS (A)` daje `+5`, potęga rzeczywista: `x^y = e^(y ln x)` przez `EXP (Y◊ LN (X))`.
- **M22** [M22 19–20]: `SIN`, `COS`, `ARCTG`, `LOG` (`LOG(X)` — `Ln x`, `x > 0`), `EXP`, `ABS`, `PWK` (`X ≥ 0`); „Wartości wszystkich funkcji standardowych traktowane są jako rzeczywiste”; funkcje wielu zmiennych tworzy się podprogramami `F...` (np. `FPOTADOB(A:B)` = `EXP(B.LOG(A))` [M22 63]). `[pewne]`

### 4.5. Funkcje definiowane (skrótowo)

W wyrażeniu funkcja definiowana wygląda jak funkcja języka: `nazwa(argumenty)`; „nazwa, różna od nazwy bloku lub nazwy funkcji języka”, a argumentami mogą być wyrażenia arytmetyczne, nazwy bloków i nazwy funkcji (definiowanych i języka) [G 39]. Typ zależy od `CALKOWITE`: całkowity tylko jeśli nazwa funkcji jest na liście `CALKOWITE`, inaczej ułamkowy [G 39, 46; C1 42]. Identyfikacja: 3 znaki nazwy funkcji i 4 znaki nazw w argumentach: `CZAS (DROGA, V)` ≡ `CZA (DROG, V)`; poprawne `DROGA (DROGA)`, `NAZWA (NAZWA (5))`; błędne `SINUS (1.7)` [G 40]. Argument pusty to kropka: „lista argumentów rozdzielonych od siebie przecinkami (lub jedno wyrażenie lub kropka)” [G 39]; w gramatyce W2 argumenty to `*nazwa` (blok), `nazwa`, wyrażenie arytmetyczne lub „pusty argument” (def. 15–16, znak w odczycie `-[?]`) [W2 192]. Nazwa podprogramu o budowie funkcji, ale „nie może występować w wyrażeniach arytmetycznych” [G 41]. Wartość funkcji definiowanej jest podstawieniem wyniku `F( ) = wyrażenie` przed `WROC`. Pozostałe szczegóły w [08-podprogramy-i-rozdzialy.md](08-podprogramy-i-rozdzialy.md).

W programach SB wszystkie funkcje definiowane mają nazwy 2–3-znakowe i są „dołączane” po programie głównym, np. `SH(X)`, `CH`, `TH`, `DLUGOSC` [SB 24–29]. Funkcja może wołać inną funkcję definiowaną: „Takie postępowanie jest dozwolone!” (`TH() = SH(X)/CH(X)`) [SB 27].

### 4.6. Potęgowanie (działanie `*`) i jego dziedzina

- **ZAM-41** [G 49–51]: wykładnik całkowity: `p2 > 0` — `p1` pomnożone `p2` razy; `p2 < 0` — „nieokreślony”; `p2 = 0` — `1` (całkowita) lub `1.` (ułamkowa), „także, gdy jednocześnie podstawa i wykładnik są zerami”. Wykładnik ułamkowy: „ma sens tylko dla podstawy większej od zera”. Błędne: `A * (-3)` (wykładnik całkowity ujemny), `A * - 3.0`, `(-7.2) * B` (podstawa ujemna, wykładnik ułamkowy) [G 51]. Typ wyniku całkowity tylko gdy oba argumenty całkowite [G 49]. Błędy wykonania: `UW` — „Ujemny wykładnik potęgi całkowitej o podstawie całkowitej lub ułamkowej, po zasygnalizowaniu błędu program liczy dalej. Wynik działania jest równy podstawie potęgi”; potęga ułamkowa jest liczona przez `LN` i `EXP`, więc mogą się pojawić `AL`, `AX`, `LN`, `EX` [G 387–389].
- **ZAM-2** [W2 108]: „Wyrażenie A * B jest całkowite wtedy i tylko wtedy, gdy zarówno A i B są całkowite; w przypadku tym wyrażenie to ma sens tylko dla B ≥ 0. W przypadku, gdy A = 0 i B = 0 maszyna sygnalizuje błąd; podobnie, gdy B jest ułamkowe i A ≤ 0, maszyna sygnalizuje błąd.”

`[sprzeczność]` `0*0`: ZAM-41 definiuje jako 1 (G 50), ZAM-2 jako błąd (W2 108). Ten przypadek dotyczy dialektów, nie błędu źródła.

---

## 5. Wyrażenia logiczne (ZAM-2: bulowskie)

Wyrażenie logiczne działa na **słowach bitowych** (ciągach bitów), nie na liczbach. Występuje tylko po prawej stronie zdania przypisującego logicznego `a [ b` (ZAM-41; `a ≡ b` w ZAM-2 i w kodzie Ferrantiego) i w zdaniu przypisania wartości funkcji `n( ) [ a` w podprogramie [G 140, 210; W2 110]. Zdania opisuje rozdział 05; tu tylko wyrażenia. Zapis oktalny i długości słów: → 03.

### 5.1. Znaki: wg druków

| Znaczenie | G (ZAM-41) | JL (ZAM-41) | C1 / W2 (ZAM-2) |
|---|---|---|---|
| przypisanie wartości logicznej | `a [ b` („znak [ oznacza przypisanie wartości”) [G 140] | `A ≡ B` w kodzie Ferrantiego, `A [ B` w kodzie M-2 [JL 28–31, 70] | `A ≡ B`; „Znak ≡ ... nie równość, lecz zmianę dotychczasowej wartości zmiennej” [W2 138; C1 22] |
| suma logiczna (alternatywa) | `+` | `+` | `+` |
| iloczyn logiczny (koniunkcja) | `◊` (w przykładach też `◇` [G 210]) | `x` lub `◊` | `×` (C1), `x` (W2) |
| negacja | `-` (w przykładach `-t`; `¬` nie występuje) | `- B` | `-` |
| przesunięcie cykliczne | `*` | `*` (`A ≡ B * n`, `B * (- n)`) | `*` (C1: `B * n`, `B * (-n)`; W2: w przykładzie `D ≡ D• (-23)` znak przesunięcia jest w druku pogrubioną gwiazdką wyglądającą jak kropka) |

Znak `¬` nie występuje w G, SB, JL, W2, C1 ani M22. `[pewne]` Negacja drukowana jest jako zwykły minus `-`. W2 `D ≡ D• (-23)`: obraz strony (p138) pokazuje pogrubiony znak podobny do kropki między `D` a `(-23)`, tak samo jak pogrubiona gwiazdka potęgi w innych miejscach druku maszynowego; odczytane jako `D * (-23)` (przesunięcie w prawo o 23). `[wniosek]` druk 

### 5.2. ZAM-41: definicje (G PDF 140–151)

- **Pierwotne wyrażenie logiczne**: liczba oktalna, zmienna prosta, wyrażenie logiczne w nawiasach okrągłych [G 141]. Błędne: `19` (cyfra 9, to nie oktalna), `A (I)` (zmienna indeksowana), `SIN (2)` (funkcja języka), `-A` (to jest wyrażenie, nie pierwotne) [G 142]. Poprawne: `77.66.55.44`, `77.66.55.44.33` (długa), `A`, `(A+(-6)◊KL◊77)` [G 141]. Zmienna prosta może zawierać ciąg bitów nadany przez zdanie arytmetyczne, logiczne, czytanie, podprogram lub pamięć pomocniczą [G 141]. Nie wolno stosować zmiennych indeksowanych (w ZAM-2 też: „W formule bulowskiej nie mogą występować zmienne indeksowane” [W2 139]).
- **Typ wyrażenia**: wartość to 24 bity (słowo krótkie, „całkowity”) albo 48 bitów (słowo długie, „ułamkowy”). Typ liczby oktalnej: do 8 cyfr krótka, 9–16 długa [G 140–141].
- **Przesunięcie** `b * p1 * p2 ...` = `((b*p1)*p2)...` (łączność lewostronna). Lewy argument `b` to pierwotne wyrażenie logiczne, prawy `p` — „bardzo proste wyrażenie arytmetyczne całkowite”: dziesiętna liczba całkowita **bez znaku**, zmienna prosta całkowita, `(-1)` lub `(-i)` w nawiasach [G 142–143]. Przesunięcie cykliczne o `|p|`; w lewo dla `p > 0`, w prawo dla `p < 0`; bit 0 wypadający z lewej wraca na pozycję 23 (krótkie) lub 47 (długie); przesunięcie o 0, 24 (krótkie) lub 48 (długie) nie zmienia argumentu; „Czas wykonania operacji zależy od tego o ile miejsc przesuwamy” [G 143–144]. Typ wyniku = typ `b`. Błędne: `A * B` (B ułamkowe), `A * 77.77.6` (drugi argument stała oktalna) [G 145]. Błąd translatora 38 „Ułamkowa liczba przesunięć w wyrażeniu logicznym” [G 380].
- **Iloczyn logiczny** `m1 ◊ m2 ◊ ...` = `(m1◊m2)◊m3`, gdzie `m` to pierwotne wyrażenie lub przesunięcie [G 145]. Wynik bitowy AND. Typ: długi, jeśli którykolwiek argument długi: „Zatem wynik jest słowem krótkim tylko wtedy, gdy oba argumenty są słowami krótkimi” [G 146]. Argument krótki przed działaniem zamieniany na długi przez dopisanie drugiego słowa złożonego z samych zer: „utworzenie słowa długiego, którego pierwszym słowem krótkim jest argument, a następne słowo krótkie składa się z samych zer” [G 146].
- **Negacja** `- t`, gdzie `t` to pierwotne wyrażenie, przesunięcie **lub iloczyn logiczny** [G 147]. Typ i długość bez zmian; negowany każdy bit [G 148]. Przykłady: `- 76.54.32.10` daje `01234567`; `- A*3 ◊ B*4` = `-((A*3) ◊ (B*4))` („na końcu wynik negujemy”); `-(-A*3◊B*4+C)` [G 148].
- **Suma logiczna** `s1 + s2 + ...` = `(s1+s2)+s3`: `s1` to dowolne z poprzednich pojęć, a **każde dalsze `s_i` ma być pierwotnym, przesunięciem, iloczynem logicznym lub negacją ujętą w nawiasy** [G 148–149]. Wynik: bitowy OR; typ jak przy iloczynie. Różnice typów rozwiązywane są tym samym dopisaniem zer [G 149].
- **Wyrażenie logiczne** = dowolne z: pierwotne, przesunięcie, iloczyn, negacja, suma [G 150].

Tabele bitów: iloczyn logiczny (0,0→0; 0,1→0; 1,0→0; 1,1→1) [G 146]; negacja (0→1, 1→0) [G 148]; suma (0,0→0; 0,1→1; 1,0→1; 1,1→1) [G 150].

**Priorytety ZAM-41** (od najwyższego): `*` (przesunięcie) > `◊` (iloczyn) > `-` (negacja) > `+` (suma). Nie ma w G listy mocy; hierarchia wynika z kolejności pojęć, a negacja obejmuje cały iloczyn: `-A*3◊B*4+C` = `(-((A*3)◊(B*4))) + C` [G 148, 150]. `[pewne]`

**Przypisanie typów w `a [ b`** [G 150–151]: gdy typ `a` i `b` różne: `a` ułamkowe, `b` całkowite — `b` rozszerzone do słowa długiego (druga połowa zerowa); `a` całkowite, `b` ułamkowe — `a` dostaje „starszą część wyniku” (pierwsze słowo krótkie). Przykłady: `A [ 77.77.77.77.1` daje `00.00.00.07.77.77.77.71` (obie strony ułamkowe); `A [ 77.77` daje `00.00.77.77.00.00.00.00` (prawa całkowita); `I [ 77` (całkowite) daje `00.00.00.77`; `I. [ 12345670.2` daje `00.00.00.01` (starsza część liczby długiej `00.00.00.01.23.45.67.02`; kropka po `I` jest w druku skanu) [G 151]. W podprogramie `n ( ) [ a` nie zmienia się typu przy przypisywaniu [G 210].

Przykład z minusem: `I [ -A + (-B)*3 + A◊66.77.77+ (-A + B)*(-1)` — „minus przed jedynką oznacza, że należy (-A+B) przesunąć o jeden w prawo: nie oznacza negacji” [G 151].

### 5.3. ZAM-2 (C1 PDF 44–45, W2 PDF 109–110, gramatyka W2 194–195)

Słowo bulowskie: 36 bitów (długie) lub 18 (krótkie) w zapisie oktalnym po 12 lub 6 cyfr z kropkami [W2 98]; „każda zapisana w maszynie liczba ułamkowa lub całkowita” może być słowem bulowskim [C1 21]. Działania: identyczność, suma, iloczyn, negacja, przesunięcie cykliczne [C1 21–25].

Definicja rekurencyjna [C1 44; W2 109–110]:

1. Zmienna prosta lub słowo bulowskie jest wyrażeniem bulowskim.
2. Jeśli A jest wyrażeniem bulowskim, nie rozpoczynającym się od znaku `-`, to `-A` jest wyrażeniem bulowskim.
3. `(A)` jest wyrażeniem.
4. Jeśli A i B są wyrażeniami, a B nie rozpoczyna się od `-`: `A + B`, `A × B` są wyrażeniami.
5. Jeśli A jest wyrażeniem, a I zmienną całkowitą lub liczbą całkowitą nieujemną: `A * I`, `A * (-I)`.

Hierarchia: „1. wykonywanie przesunięć `*`, 2. wykonywanie iloczynów bulowskich `×`, 3. wykonywanie sum i negacji `+ -`. Z dwu działań wykonuje się najpierw to, które jest zamknięte w większej ilości nawiasów. W przypadku równej ilości nawiasów wykonuje się to, które jest wymienione w liście hierarchii we wcześniejszej kolejności. Działania, zamknięte w jednakową ilość nawiasów i stojące na liście hierarchii w tym samym punkcie, wykonuje się kolejno od lewej do prawej strony wyrażenia bulowskiego.” [C1 44; W2 110] `[pewne]`

Przykłady z druku: `A + BETA`, `A + (-C) × D28`, `C * (-2) + KSI`, `G × 000.077.777.760` (W2: `Gx000.007.777.760`), `A × (-B) + (-A) × B` [C1 43; W2 109] — w ZAM-2 negacja i suma są **na jednym poziomie** (punkt 3), a negacja (`-A`) stoi tylko tam, gdzie nie ma poprzedzającego znaku `+`/`-`; przykłady zawsze piszą `(-C)` w nawiasach.

**Gramatyka W2 (def. 33–36)** [W2 195; obraz p195]:

```
33.<wyraż. bulowskie>      ::= [<wyr. bulowskie> +] <koniunkcja>
34.<koniunkcja>            ::= [<koniunkcja> x] <przesunięcie>
35.<przesunięcie>          ::= { <proste wyr. bulowskie> | <przesunięcie> } [ * { (-{<nazwa>|<całkowita>}) | <nazwa> | <całkowita> } ]
36.<proste wyraż. bulowskie> ::= { <słowo bulowskie krótkie> | <słowo bulowskie długie> | <nazwa> | (-<proste wyraż. bulowskie>) | (<wyraż. bulowskie>) }
```

(W def. 36 druk ma przy dwóch ostatnich alternatywach tylko otwierający nawias: `( - <proste wyraż. bulowskie>`, `( <wyraż. bulowskie, 33>`; zamknięcie pominięte w druku [obraz p195].) Gramatyka mówi więc, że **negacja stoi wyłącznie jako `(-prosty)` w nawiasach** (czyli najsilniej wiąże się z pierwotnym), a priorytety to `*` > `x` > `+` (negacja nie jest osobnym poziomem), czyli nieco inaczej niż w tekście §6 (gdzie negacja jest razem z sumą). `[sprzeczność]` tekst C1/W2 (hierarchia: negacja z sumą) vs gramatyka W2 (negacja `(-p)` w nawiasach jako element prosty): w obu wersjach zapisy z nawiasami dają ten sam wynik; różnią się tylko zapisy z `-` bez nawiasów (np. `-A×B`), które gramatyka W2 odrzuca, a tekst dopuszcza (z hierarchii wynika `-(A×B)`, tak samo jak w G [G 148]). Przykłady JL (`d[-c`, ZAM-41) pokazują, że w praktyce pisano `-c` bez nawiasów na początku wyrażenia [JL 155].

### 5.4. Porównanie ZAM-41 i ZAM-2 (wyrażenia logiczne)

| Cecha | ZAM-41 (G) | ZAM-2 (C1/W2) |
|---|---|---|
| długość słowa | 24 / 48 bity (krótkie, długie) [G 140] | 18 / 36 bitów [W2 98] |
| operatory | `* ◊ + -` | `* × + -` |
| priorytet | `*` > `◊` > `-` > `+` | `*` > `×` > `+`, `-` (razem) [C1 44] |
| negacja bez nawiasów | tak na początku; obejmuje iloczyn (`-A*3◊B*4`) [G 148] | tak na początku (C1/W2 tekst); negacja tylko `(-p)` wg gramatyki [W2 195] |
| negacja w sumie nie na początku | tylko w nawiasach: `A + (-B)` [G 148–150] | tylko w nawiasach [C1 44] |
| przesunięcie: prawy argument | liczba całkowita bez znaku, zmienna całkowita, `(-1)`, `(-i)` [G 142] | liczba całk. nieujemna lub zmienna całk.; `(-I)` [C1 44] |
| wynik mieszanych typów | zawsze długi; krótki rozszerzany zerami z prawej (drugie słowo zerowe) [G 146] | nie dotyczy (ZAM-2 ma jeden rodzaj słowa) `[wniosek]` |
| znak przypisania | `[` (M-2), `≡` (Ferranti) | `≡` |
| G Dodatek C c) | „Różnice w długości słów obu maszyn spowodowały różnice w interpretacji operacji logicznych w wyrażeniach logicznych” [G 326] | |

Przykład z maską oktalną ma w C1 `G × 000.077.777.760`, a w W2 `Gx000.007.777.760` (inne cyfry: 077 / 007; obie stałe mają 12 cyfr, czyli są długimi słowami ZAM-2) [C1 43; W2 109]. Jeden z druków jest błędny `[sprzeczność]` (drobna, bez wpływu na reguły). Przykład W2 `SDF ≡ 0000.4567.3241× A` [W2 138] także ma 12 cyfr.

---

## 6. Relacje w `GDY` (jako wyrażenia warunkowe)

Samo zdanie `GDY` jest opisane w rozdziale 05. Tu tylko relacje.

### 6.1. ZAM-41 (G PDF 85–88)

- Postać `GDY a { > | ] } b : e1, INACZEJ e2` oraz `GDY a = b : e1, INACZEJ e2`; `a` i `b` są wyrażeniami arytmetycznymi [G 85, 87]. „Znaki > i ] są równoważne i można używać dowolnego z nich.” [G 85] `[pewne]`
- Kolejność: obliczana jest wartość `a`, potem `b`, potem następuje porównanie [G 85]. `[pewne]`
- Różne typy: „wartość wyrażenia całkowitego jest sprowadzana do postaci ułamkowej” przed porównaniem [G 85, 87]. `[pewne]`
- **Zero ze znakiem:** `>`: „Jeżeli oba wyrażenia mają wartości równe zero, to niezależnie od znaków (zera mogą być dodatnie i ujemne) uważa się relację za niespełnioną.” `=`: „W przypadku gdy oba wyrażenia mają wartości równe zero, relacja jest spełniona niezależnie od ich znaków.” [G 85, 87] `[pewne]` (ujemne zero istnieje w reprezentacji całkowitej znak-moduł, → 03).
- Relacji „mniejsze” nie ma: SB: „dopuszczalny jest tylko znak ] (a nie <)” [SB 44]. G zna tylko `>` / `]` i `=`; M22 ma trójkierunkowe `GDY a:b SKOCZ DO ujemna:zerowa:dodatnia` [M22 24]. `[pewne]`
- Równość liczb ułamkowych: „Ze względu na akumulację błędów przy liczeniu wartości wyrażeń arytmetycznych ułamkowych, warunek a = b ( dla ułamkowego a lub b) może nigdy nie być spełniony.” [G 87]; SB: „równość 0.1 + 0.1 + 0.1 = 0.3 nie jest spełniona ściśle w układzie dwójkowym przy ograniczonej ilości cyfr” [SB 45]. `[pewne]`

Przykłady z druku: `GDY A > .07 : 1, INACZEJ 2`; `GDY SIN (X) > 0 : NASTEPNY, INACZEJ 1A`; `GDY I > 7 : 1, INACZEJ NASTEPNY`; `GDY A (I) > Z : 3, INACZEJ 2` [G 85–86]; `GDY A-B/C=0 : 77, INACZEJ NASTEPNY`; `GDY DOKL (I,J) = EPSYLON : 1, INACZEJ 2`; `GDY I = 4 : 2, INACZEJ NASTEPNY` [G 87–88].

### 6.2. SB

`GDY DELTA ] 0 : 1, INACZEJ 2`, `GDY B ] S : NASTEPNY, INACZEJ 1`, `GDY A ]0 : NASTEPNY, INACZEJ 5`, `GDY DELTA=0:1, INACZEJ 3` [SB 44–47]. W SB znak `]` bywa niepewny (`DELTA >[?] 0` w objaśnieniu), ale w kodzie programu jest `]` [SB 44]. `[pewne]`

### 6.3. ZAM-2 (W2 PDF 134–135; JL)

`GDY A>B : α, INACZEJ β`; `GDY A = B : α, INACZEJ β`. Przykłady: `GDY A×X + B>0 : 1A, INACZEJ 4B`, `GDY 0>X : 81, INACZEJ NASTĘPNY`, `GDY B (I,J)>C (I) : INACZEJ NASTĘPNY 2` (odręczny dopisek `∧ 2` w egzemplarzu), `GDY ALFA (I, K + 4) = 0 : NASTĘPNY, INACZEJ 4C` [W2 134]. Uwagi: „Wartości A i B mogą mieć ten sam lub różny charakter” i „Wartość wyrażenia A-B nie może przekraczać przyjętej skali obliczeń” [W2 134] — w ZAM-2 porównanie jest więc robione przez **odejmowanie** (stąd ograniczenie zakresu), a nie wprost `[wniosek]`. W2 nie mówi o zerze ze znakiem (arytmetyka ZAM-2 w stałym przecinku; pytanie otwarte 7). JL: `>` w kodzie Ferrantiego, `]` w kodzie M-2 [JL 67].

---

## 7. Kolejność obliczania, efekty uboczne, typ wyniku

**Kolejność obliczania argumentów.** Dla każdego dwuargumentowego działania źródła G podają: najpierw wartość lewego argumentu, potem prawego, potem działanie (potęga [G 49], iloczyn [G 52], iloraz: dzielna, potem dzielnik [G 53], różnica: odjemna, odjemnik [G 55], suma: lewy, prawy [G 57]; w logicznych: lewy, potem prawy [G 143, 145, 149]; w `GDY`: `a`, potem `b` [G 85]). C1/W2: „kolejno od lewej do prawej” przy równej mocy [C1 42]. `[pewne]` Przy braku efektów ubocznych (poniżej) kolejność obliczania argumentów nie wpływa na wynik.

**Przykład rozbioru G (iloraz):** `OMO ◊ SUM * COS (Y+Z ◊ 3) / 7.2 E-2 * W(I,2)*(A-3/Y+ALA * 8)`: „Aby obliczyć wartość d_1 należy najpierw obliczyć wartość iloczynu `OMO ◊ SUM * COS(...)`, ... liczymy potęgę `SUM * COS (Y+Z ◊ 3)` ... Po policzeniu wartości argumentu funkcji COS i wartości funkcji liczymy wartość potęgi. Mając wartość OMO i potęgi możemy liczyć wartość dzielnej (d_1). Podobnie liczymy wartość dzielnika (d_2), a dopiero później obliczamy wartość ilorazu” [G 54].

**Efekty uboczne.** Wyrażenie arytmetyczne nie zmienia zmiennych programu (żadne działanie nie przypisuje), ale:

- funkcja definiowana wykonuje podprogram; jego zmienne są lokalne [SB 26], ale bloki podstawione przez nazwę mogą być w nim zmieniane [G 45];
- `SUM`/`ILN` zmieniają swoją zmienną kontrolującą (sterowana pętlą `POWTORZ`) [G 305–306];
- „argument poprzednio podstawiony” do `SIN` jest niszczony przez `COS`, a `SIN` i `COS` przez `TG`, `ASN` przez `ACS` — implementacyjny detal translatora (wspólna biblioteka); nie ma sensownego skutku dla programisty `[wniosek]`;
- nadmiar całkowity w wyrażeniu ustawia **wskaźnik nadmiaru stałoprzecinkowego** (zdanie `GDY BYL NADMIAR`) [G 58]; nadmiar zmiennoprzecinkowy może zatrzymać program lub — przy `NIWELUJ NADMIARY: TAK` — zastąpić wynik zerem (niedomiar) albo `±(1−2^−38)·2^255` (nadmiar) [G 58–59, 253; SB 16–17]. → 03.

**Zmienne bez wartości.** „Wszystkie zmienne w wyrażeniu muszą mieć nadane wartości ... W przeciwnym przypadku działanie będzie wykonywane na wartościach przypadkowych znajdujących się w pamięci maszyny.” [G 58]; C1/W2: „muszą mieć uprzednio określone wartości” [C1 43; W2 108]; JL 83 tak samo. `[pewne]`

**Typ wyniku wyrażenia** (→ 03): całkowity tylko wtedy, gdy wszystkie składniki i działania dają typ całkowity; wynik dzielenia `/` jest zawsze ułamkowy; `+ - ◊ *` dają całkowity tylko dla dwóch całkowitych argumentów [G 46, 49, 52–58; C1 42; W2 107–108; JL 83]. Typ stałej zależy od zapisu (kropka = ułamkowa), zmiennej, tablicy i funkcji definiowanej od `CALKOWITE`, funkcji języka od Dodatku B [G 46]. Typ wyrażenia w nawiasach i ze znakiem jest taki, jak wewnętrznego [G 46, 57]. C1/W2 dodają regułę: ułamkowe składniki dozwolone tylko pod znakami funkcji całkowitych (`ENT`, `SGN`): „wyrażenie ma wartość całkowitą wtedy i tylko wtedy, gdy wszystkie występujące w nim liczby ułamkowe, zmienne ułamkowe, znaki dzielenia i funkcje ułamkowe znajdują się w wyrażeniu pod znakami funkcji o wartościach całkowitych” [C1 42; W2 108] (np. w indeksie `ENT(6/3)`, bo „funkcja ENT ma wartość całkowitą” [SB 75]). Jako argument wymagający typu całkowitego (indeks, wykładnik, argument funkcji całkowitej) wyrażenie ułamkowe jest błędem translatora 30 „Typ wyrażenia jest ułamkowy, a powinien być całkowity” [G 379; SB 96]; a odwrotnie: 23 „Argument jest całkowity, a powinien być ułamkowy” [G 379; SB 96]. W ZAM-41 wynik wyrażenia przypisywany do zmiennej innego typu jest przekształcany (zaokrąglenie przy ułamkowe→całkowite) [G 61–62] (→ 03).

**Skala (ZAM-2).** Wyrażenie ułamkowe jest liczone w skali ostatniego `USTAW SKALE`; wszystkie stałe i zmienne ułamkowe muszą być w tej skali; wyniki pośrednie muszą mieścić się w zakresie skali, inaczej wskaźnik nadmiaru = 1 [C1 43; W2 108–109]. W ZAM-41 wprowadzono działania zmiennoprzecinkowe i zdania skali są pomijane [G 326–327]. → 03.

---

## 8. Przypadki testowe

Wartości oznaczone `[źródło]` podaje sama książka. Wartości `[obliczone]` obliczone (nie występują w druku) i traktowane jako `[wniosek]`. Typ w nawiasie: c = całkowity, u = ułamkowy.

### 8.1. Priorytety i łączność (arytmetyka, ZAM-41)

| Wejście | Rozbiór / wynik | Źródło |
|---|---|---|
| `G ◊ H/F` | `(G ◊ H) / F` | [G 54] |
| `A ◊ B/C ◊ D` | `(A ◊ B) / (C ◊ D)`; dla A=2, B=3, C=4, D=5 daje `0.3`, a nie `7.5` (lewostronnie) `[obliczone]` | [G 54] |
| `7 - 3 + 8 - 4` | `(7 - 3) + (8 - 4)` = `8` (c) | [G 57] |
| `4/2` | `2.0` (u) | [G 54] |
| `2 ◊ 3` / `2 ◊ 3. 0` | `6` (c) / `6.` (u) | [G 52] |
| `I * 3` | `I × I × I` | [G 50] |
| `A * B * 2` | `(A^B)^2` (lewostronnie); dla A=2, B=3: `64`, nie `512` `[obliczone]` | [G 50] |
| `(A+B) * 2` | `(A+B)^2` | [G 50] |
| `2 ◊ A * B * 3` | `2 ◊ ((A^B)^3)` | [G 52] |
| `I * 3 ◊ 6 * I` | `I^3 × 6^I` (c); dla I=2: `288` `[obliczone]` | [G 52] |
| `OMO ◊ SUM * COS (Y+Z ◊ 3) / 7.2 E-2 * W(I,2)*(A-3/Y+ALA * 8)` | rozbiór w druku: iloraz, `d_1` = iloczyn `OMO ◊ (SUM * COS(...))`, `d_2` = iloczyn dwóch potęg; kolejność w §7 | [G 54] |
| `G ◊ H / F - 4/3 -2` | różnica trzech składników `r_1 = G◊H/F`, `r_2 = 4/3`, `r_3 = 2` | [G 56] |
| `OMO ◊ SUM * COS (Y-Z ◊ 3) / 7 . E+2 * W (I,2) - 1` | `r_1` = iloraz, `r_2 = 1` | [G 56] |
| `7.E -2 * W(I,2) * (A - 3/Y + ALFA * 8)` | potęga trzech pierwotnych: `(7.E-2 * W(I,2)) * (...)` | [G 50] |
| `(A+SIN(X◊B))`, `B(I,7+J)`, `I(2,7)`, `(-2)` | poprawne pierwotne | [G 47] |
| `- 2 - 4`, `+ 7 + 2`, `- SIN (X) ◊ 2 / PI` | poprawne wyrażenia (ze znakiem); `PI` jest zwykłą zmienną, nie stałą języka `[wniosek]` | [G 57] |

### 8.2. Zapisy błędne (translator powinien odrzucić)

| Zapis | Powód | Źródło |
|---|---|---|
| `-2` (jako pierwotne), `1A`, `77.77.00.12` | liczba ze znakiem, etykieta, stała oktalna w wyrażeniu arytmetycznym | [G 47] |
| `A * (-3)` | wykładnik całkowity ujemny (przy wykonaniu: błąd `UW`) | [G 51, 387] |
| `A * - 3.0` | znak nie może stać w potędze | [G 51] |
| `(-7.2) * B` | podstawa ujemna, wykładnik ułamkowy | [G 51] |
| `2 A`, `(A+B) (A-B)`, `AB` (jako iloczyn) | brak znaku `◊` | [G 53] |
| `2 ◊ - 3`, `A / - B`, `- 2 - 3` (jako różnica) | znak jednoargumentowy w środku | [G 53, 55–56] |
| `A / B / 0.0` | dzielenie przez zero (błąd wykonania `ZZ`) | [G 55, 390] |
| `A(1.3)`, `A(1-7)` | indeks ułamkowy, indeks ujemny | [G 38] |
| `5 + -7`, `5 ◊ -7`, `(2 - 7) 5`, `2 * -3` | źle; dobrze: `5 + (-7)`, `5 ◊ (-7)`, `(2 - 7) ◊ 5`, `2 * (-3)` | [SB 18] |
| `A + / B`, `A + -4.5678`, `A * * C`, `(A + B)C` | nie są wyrażeniami | [C1 41; W2 107] |
| `A = CAŁKA(A,B,ABS( ),EPSILON)` | `ABS` podstawione przez nazwę | [C1 40; W2 105] |
| `SINUS (1.7)` | nazwa funkcji definiowanej `SIN` zlewa się z funkcją języka | [G 40] |
| `COS` jako nazwa zmiennej | zlewa się z funkcją | [SB 22] |
| niezbilansowane nawiasy | translator: błąd 39 | [G 380; SB 96] |
| wyrażenie ułamkowe tam, gdzie wymagane całkowite (indeks, wykładnik przesunięcia) | translator: błąd 30; 38 dla przesunięcia | [G 379–380] |

### 8.3. Przypisania, typy, funkcje

| Wejście | Wynik | Źródło |
|---|---|---|
| `A = 7.6` ; `I = A` | `I = 8` | [G 62] |
| `I = 7.5` | `I = 8` (zaokrąglenie ułamkowe→całkowite) | [G 62] |
| `A = I + 1` (I=8) | `A = 9.` | [G 62] |
| `I1=10 * 8./10 * 6.` | `(10^8.) / (10^6.)` zaokrąglone do całkowitego; po doliczeniu `100` `[obliczone]` (książka nie podaje wartości, wykładniki ułamkowe liczone przez `LN`/`EXP`) | [G 62] |
| `X = - X` | zmiana znaku | [G 62] |
| `PWK(9)` | `3.` (u) | [G 41] |
| `DIV (10,4)` | `2` (c) | [G 41] |
| `A = - 5 ; Z = ABS (A)` | `Z = +5` | [JL 81] |
| `(*T)=SU(*U,*V,6/3)` | argument `6/3` jest ułamkowy (jak `2.0`); `ENT(6/3)` jest całkowite | [SB 75] |
| `C=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))`, `CALKOWITE:N,M,C,SILNIA`, N=10, M=3 | iloraz u, przypisane do całkowitego `C`; wynik `120` `[obliczone]` | [SB 70–71] |
| SB §5: `Y= ((3◊0.5*2-4.27)◊0.127)◊(7+3.21)/(457*(-0.35))` | ≈ `-38.9352` `[obliczone]` (druk PDF 15 ma niezbilansowane nawiasy; wersja PDF 17 z `(-0.35)`); drukowane `DRUKUJ (5.2):Y` | [SB 15, 17] |
| SB §7: `X1 = (-B - PWK(DELTA)) / (2◊A)`, `X2 = (-B + PWK(DELTA)) / (2◊A)` dla A=1, B=-3, C=2 | `DELTA = B*2 - 4◊A◊C = 1`; przy odczycie `(-B)-PWK`: `X1 = 1`, `X2 = 2` `[obliczone]` | [SB 22] |
| JL: potęga rzeczywista `x^y` przez `EXP (Y◊ LN (X))` | | [JL 81] |

### 8.4. Wyrażenia logiczne (ZAM-41)

| Wejście | Wynik | Źródło |
|---|---|---|
| `77 * 3` | `770` (krótkie słowo `00.00.07.70`) | [G 145] |
| `77 * 9 * (-9)` | równe argumentowi (`77`) | [G 145] |
| `77 * 3 * 9 * 1` | to samo co `77 * 13` | [G 145] |
| `A * I`, `I = -2` | przesunięcie cykliczne w prawo o 2 | [G 145] |
| `654321 ◊ 777777` | równe pierwszemu argumentowi (całkowite) | [G 147] |
| `765.765.40 ◊ 012.345.67` | `000.345.40` (bitowo: `111 110 101 111 110 101 100 000` ◊ `000 001 010 011 100 101 110 111` = `000 000 000 011 100 101 100 000`) | [G 147] |
| `654321 ◊ 77.77.77.77.7` | `00.65.43.21.00.00.00.00 ◊ 00.00.00.07.77.77.77.77 = 00.00.00.01.00.00.00.00` (zamiana całkowitej na długą) | [G 147] |
| `- 76.54.32.10` | `01234567` (`01.23.45.67`) | [G 148] |
| `-A*3◊B*4+C` | `(-((A*3)◊(B*4))) + C` | [G 148, 150] |
| `A * B` (B ułamkowe), `A * 77.77.6` | błędne (przesunięcie ułamkowe; stała oktalna w wykładniku) | [G 145] |
| `19`, `A (I)`, `SIN (2)`, `-A` jako *pierwotne* logiczne | błędne | [G 142] |
| `A [ 77.77.77.77.1` (A u) | `00.00.00.07.77.77.77.71` | [G 151] |
| `A [ 77.77` (A u) | `00.00.77.77.00.00.00.00` | [G 151] |
| `I [ 77` (I c) | `00.00.00.77` | [G 151] |
| `I. [ 12345670.2` (I c) | `00.00.00.01` (starsza część liczby długiej) | [G 151] |
| `I [ -A + (-B)*3 + A◊66.77.77+ (-A + B)*(-1)` | `(-A+B)*(-1)` to przesunięcie w prawo o 1, nie negacja | [G 151] |

**Przykład JL nr 13 (zweryfikowany obliczeniem)** [JL 155–157]. Program (kody M-2): `czytaj oktalnie:c` z danych `43576102`, następnie `d[-c`, `e[c+d`, `f[c*(-2)`, `g[c*2`, `h[c◊e`, `drukuj oktalnie:...`. Wydruk maszyny (SO 141, 10.5.72):

```
43.57.61.02 34.20.16.75 77.77.77.77 50.73.74.20 16.77.04.12 43.57.61.0[?]
 c           d=-c        e=c+d       f=c*(-2)    g=c*2       h=c◊e
```

Sprawdzenie obliczeniem (24 bity): `~c = 34.20.16.75`, `c|~c = 77.77.77.77`, rotacja w prawo o 2 = `50.73.74.20`, rotacja w lewo o 2 = `16.77.04.12`, `c & e = c`. Wszystkie wartości zgodne z wydrukiem; ostatnia cyfra `h` w skanie nieczytelna (`[?]`). `[pewne]` To najlepszy pełny przypadek testowy wyrażeń logicznych w źródłach.

### 8.5. Wyrażenia bulowskie ZAM-2 (słowa 5-bitowe, przykłady objaśniające C1 22–25)

| Zapis | Przykład C1 |
|---|---|
| `A ≡ B + C` | `01011 + 01101 → 01111` |
| `A ≡ B × C` | `11010 × 01101 → 01000` |
| `A ≡ -B` | `B = 10010 → A = 01101` |
| `A ≡ B * 2` | `00110 * 2 → 11000` |
| `A ≡ B * (-2)` | `00110 * (-2) → 10001` |
| `A ≡ B * 1`, `B = 10100` | `01001` (przykład w tekście) |
| `A ≡ B * (-1)`, `B = 00101` | `10010` |

Oktalnie: `001|011|000|010|110|111|011|000|100|010|101|110` = `130267304256` = `130.267.304.256` [C1 25–26]. (To tylko objaśnienie; słowo maszynowe ZAM-2 ma 36 bitów, ZAM-41 24 lub 48.)

### 8.6. Relacje `GDY`

- `GDY 0 > 0` (oba zera, dowolne znaki): relacja niespełniona → gałąź `INACZEJ` [G 85]. `GDY 0 = -0`: spełniona [G 87].
- `GDY A = B` z liczbami ułamkowymi: może nie być spełniona; `0.1 + 0.1 + 0.1 = 0.3` — niespełniona ściśle [SB 45; G 87].
- Całkowite porównywane z ułamkowym: całkowite zamieniane na ułamkowe [G 85, 87].

### 8.7. Błędy wykonania wyrażeń (G Dodatek H)

| Sytuacja | Skutek | Źródło |
|---|---|---|
| `LN(X)`, `X ≤ 0` | sygnalizacja `LN`, wartość funkcji = wartość argumentu, program liczy dalej | [G 388] |
| `EXP(X)` poza zakresem | `EX`, wartość = argument | [G 388] |
| `TG`, cosinus = 0 | `TG`, wartość 0 | [G 389] |
| `ARC(0,0)` | `AR`, wartość 0 | [G 387] |
| `MOD(X,0)`, `DIV(X,0)` | zapalony nadmiar, wartość 0 | [G 303] |
| potęga całkowita o ujemnym wykładniku | `UW`, wynik = podstawa, program liczy dalej | [G 389] |
| dzielenie ułamkowe przez zero | `ZZ`, zatrzymanie (przyczyna zakończenia 77) | [G 390] |
| nadmiar/podmiar ułamkowy | `ZN`/`ZP` zatrzymanie (77) albo, przy `NIWELUJ NADMIARY: TAK`, zero / ±maksimum | [G 390, 253] |
| nadmiar całkowity | wskaźnik nadmiaru stałoprzecinkowego + błędna wartość | [G 58] |
| funkcja matematyczna z argumentem bez wartości | `AS`, `CA`, `AP`, `AV`, `AX` itd. (argument nieułamkowy) | [G 386–387] |

---

## 9. Wskazówki dla implementacji

Wszystko poniżej to `[wniosek]` z cytowanych reguł, o ile przy punkcie nie podano inaczej.

### 9.1. Gramatyka wyrażeń arytmetycznych gotowa do parsera (ZAM-41, wg G)

```
wyrażenie  ::= [ '+' | '-' ] suma                    ; znak tylko na początku (także po '(' , ',' , '=')
suma       ::= różnica { '+' różnica }
różnica    ::= iloraz  { '-' iloraz }
iloraz     ::= iloczyn { '/' iloczyn }
iloczyn    ::= potęga  { '◊' potęga }               ; '◊' obowiązkowe, w ZAM-2 '×', w JL też 'x'
potęga     ::= pierwotne { '*' pierwotne }          ; w druku '*' (czasem 'ж'/'*'), łączność lewostronna
pierwotne  ::= stała_dziesiętna
             | nazwa                                ; zmienna prosta (lub element zerowy bloku)
             | nazwa '(' lista_wyrażeń ')'          ; zmienna indeksowana albo funkcja
             | '(' wyrażenie ')'
lista_wyrażeń ::= wyrażenie { ',' wyrażenie }       ; argumenty funkcji definiowanych także: '*' nazwa (blok), nazwa funkcji, '.' (pusty)
```

- Struktura `suma`/`różnica` odtwarza G dosłownie: `a - b + c` → `(a-b)+c`, `a + b - c` → `a + (b-c)`. Dla ZAM-2 (gramatyka W2 def. 27) `+`/`-` są jednego poziomu i lewostronne: `wyrażenie ::= [znak] iloraz { ('+'|'-') iloraz }`. Wartości w arytmetyce dokładnej są te same, różnią się przypadki z nadmiarem pośrednim lub zaokrągleniem. Dla ZAM-41 przyjąć G.
- Znak jednoargumentowy zależy od dialektu (§2.4a), a stałe nie zawierają znaku.
  - **ZAM-41 (G):** znak obejmuje całe wyrażenie po sobie: `wyrażenie ::= ['+'|'-'] suma`. Stąd `-2-4` = `-(2-4)` = 2 i `-A+B` = `-(A+B)`.
  - **ZAM-2 (W2, def. 27):** znak wiąże pierwszy iloraz: `-2-4` = `(-2)-4` = −6.
  - Ten przypadek trzeba koniecznie dać do testów obu trybów.
- Odrzucać: dwa operatory z rzędu, `)(` , `2A`, `AB` (to nazwa), stałą oktalną w wyrażeniu arytmetycznym, `*` z wykładnikiem w postaci znaku (`A * -3`).
- Spacje są nieistotne wszędzie poza zwrotami i tekstami; tokenizować po usunięciu spacji i **pamiętać o identyfikacji pierwszych znaków nazwy** (4 dla zmiennej i etykiety, 3 dla funkcji) [G 32; SB 22]. Skutek: `ALF A` = `ALFA`, `2 ◊ 3. 0` = `2◊3.0`, `7.E -2` = `7.E-2`.
- Odróżnianie `NAZWA(...)`: indeks czy funkcja. Wymaga tablicy symboli: nazwa zadeklarowana przez `BLOK`/`TABLICA`/`STRUKTURA` to zmienna indeksowana; nazwa na liście funkcji języka lub zdefiniowana przez `PODPROGRAM` to funkcja (nazwy bloków i funkcji są rozłączne [G 39]); nazwa bez nawiasów to zmienna prosta albo element zerowy bloku [G 38].

### 9.2. Typowanie i wartość

- Typ wyrażenia ustalany jest **statycznie, w translacji** (błędy 23, 30, 38 są błędami translatora). Interpreter może typować przy parsowaniu: stała z kropką lub `E` = u; zmienna/blok/funkcja z `CALKOWITE` = c; funkcja języka wg Dodatku B; `/` zawsze u; `+ - ◊ *` = c tylko przy dwóch c. W ZAM-2 dodatkowo reguła „pod znakiem funkcji całkowitej” (→ §7).
- Zmiana typu przy mieszaniu: c → u bez zmiany wartości; u → c przez zaokrąglenie do całości i ustawienie wskaźnika nadmiaru przy przekroczeniu zakresu (→ 03). Porównania `GDY` redukują c do u.
- Potęga: całkowity wykładnik > 0 to wielokrotne mnożenie; 0 daje `1`/`1.` także dla `0*0` (ZAM-41); ujemny całkowity wykładnik to błąd `UW` z wynikiem = podstawa; wykładnik ułamkowy tylko dla podstawy > 0 (przez `LN`/`EXP`, błędy `AL/AX/LN/EX`). ZAM-2 inaczej dla `0*0` (§4.6).
- Błędy wykonania w G są „miękkie” (komunikat z gwiazdkami, program liczy dalej z zadaną wartością zastępczą) albo „twarde” (przyczyna zakończenia 77, 62 itd.). Interpreter powinien rozróżniać oba rodzaje i emitować dwuliterowy kod [G 386, 390].
- Zmienna bez wartości: G mówi o „wartościach przypadkowych znajdujących się w pamięci maszyny” [G 58]. Zachowanie nie jest do odtworzenia bit w bit; sensowny wybór to błąd lub zero. W ZAM-41 funkcje (np. `SIN`) zgłaszają `AS` i podobne tylko wtedy, gdy słowo nie jest znormalizowaną liczbą ułamkową.

### 9.3. Wyrażenia logiczne

```
wyr_log   ::= suma_log
suma_log  ::= składnik_log { '+' iloczyn_log }              ; dalszy składnik nie może zaczynać się od '-' (tylko '(-...)')
składnik_log ::= [ '-' ] iloczyn_log                         ; negacja obejmuje cały iloczyn, tylko na początku sumy
iloczyn_log ::= przesunięcie { '◊' przesunięcie }
przesunięcie ::= pierwotne_log { '*' wykładnik_przesunięcia }
wykładnik_przesunięcia ::= liczba_dziesiętna_całk | zmienna_całk | '(' '-' ( liczba | zmienna_całk ) ')'
pierwotne_log ::= liczba_oktalna | zmienna_prosta | '(' wyr_log ')'
```

- Słowo to 24 bity (krótkie) lub 48 (długie); bit 0 jest **najstarszy (lewy)**; przesunięcie dodatnie = rotacja w lewo (bit 0 wraca na 23/47) [G 143–144]. Przesunięcie o `n` ≡ `n mod 24` (lub 48); w prawo rotacja w drugą stronę.
- Typ wyniku `◊`, `+`: długi, jeśli którykolwiek argument długi; krótki jest rozszerzany dopisaniem drugiego słowa zer. Przypisanie `a [ b`: dopasowanie długości (krótki → długi z zerami; długi → krótki: pierwsze słowo) [G 146, 150–151].
- Odrzucać: zmienną indeksowaną, funkcję, liczbę dziesiętną (cyfry 8/9 w oktalnej: błąd translatora 9), ułamkowy wykładnik przesunięcia (błąd 38).
- Znaki przypisania: `[` (kod M-2) i `≡` (Ferranti) oznaczają to samo [JL 28–31, 70]; interpreter powinien przyjąć oba. Znak `]` jest relacją „większe” w kodzie M-2, `>` w Ferrantim. To samo dla mnożenia: `◊` i `x`.
- Przykład JL 13 (§8.4) wystarcza do pełnego testu rotacji, negacji, sumy i iloczynu.

### 9.4. Funkcje

- Funkcje matematyczne liczyć w arytmetyce ułamkowej ZAM-41 (mantysa 38 bitów); bit w bit odtworzenie wyników `SIN`, `LN`, `EXP`, `PWK` jest niemożliwe bez dostępu do podprogramów bibliotecznych (Dodatek B opisuje tylko dziedziny i błędy) `[wniosek]`. Warto traktować dokładność jako parametr testów.
- `PWK` w ZAM-41: `sgn X · √|X|` dla dowolnego `X` (nie błąd dla ujemnych) [G 300] — odmiennie niż M22 (`X ≥ 0`) [M22 20].
- `ENT`: część całkowita bez zaokrąglenia (obcięcie? kierunek dla liczb ujemnych niepodany; → pytanie 5). `DIV`, `MOD` — całkowite (`DIV(10,4)=2`); znak reszty dla ujemnych niepodany. `MAX`/`MIN` — dowolna liczba argumentów; typ c tylko gdy wszystkie c.
- `SUM`/`ILN`: pętla `POWTORZ : I = N(-1)0`; po wykonaniu `I` zostaje zmienione (w druku nie podano wartości końcowej `I`; z kodu równoważnego `POWTORZ` wynika `I = 0`) `[wniosek]`. Iloczyn startuje od 1.
- Typy argumentów funkcji: `MOD`, `DIV`, pierwsze dwa argumenty `SUM`/`ILN`, argumenty `CHR`, `BTM` muszą być całkowite, a `ENT` ma argument ułamkowy [G 302–307]. Translator zgłasza błąd 23 „Argument jest całkowity, a powinien być ułamkowy” albo 30 „Typ wyrażenia jest ułamkowy, a powinien być całkowity” [G 379]; przy funkcjach matematycznych całkowity argument jest po prostu zamieniany na ułamkowy [G 298–301].

### 9.5. Rozszerzenia dialektów

Interpreter wielodialektowy powinien parametryzować: znak mnożenia (`◊`, `×`, `x`, `.`), listę funkcji (`TG`/`TNG`, `DIV`, `SKL`, `SUM`, `ILN` itd.), poziomy `+`/`-`, rozmiar słowa w operacjach logicznych (24/48 vs 18/36), wartość `0*0` i znaki relacji (`>`, `]`).

---

## 10. Pytania otwarte

1. **Znak `◇`** w G 206, 210, 217 (`7 ◇ 4`, `7.77.3 ◇ A`, `BLOK (12 ◇ 2 + 7 + 2)`). Prawdopodobnie ten sam znak co `◊`; druk nie objaśnia. Obejrzeć obrazy PDF 206, 210, 217.
2. **Wiązanie znaku jednoargumentowego.** G 56–57 mówi wprost, że `- 2 - 3` to wyrażenie `-(2-3)`, a nie różnica. Gramatyka W2 (def. 27) wiąże znak z pierwszym ilorazem, czyli `(-2)-3`. Przyjęto odczyt zależny od dialektu (§2.4a, §9). Otwarte zostaje, czy to rzeczywista różnica dialektów, czy tylko inne sformalizowanie tego samego translatora. Żadne źródło nie drukuje wartości liczbowej takiego wyrażenia.
3. **Mnożenie i dzielenie: jeden poziom czy dwa.** G (`A ◊ B/C ◊ D` = `(A◊B)/(C◊D)`), C1/W2 (lista mocy: `×` 3, `/` 4) i gramatyka W2 (def. 28–29) mówią o dwóch poziomach; JL §8.2.9 daje jeden poziom dla `◊` i `/`, `-` i `+` (`[sprzeczność]` JL 82 vs G 54, 57; C1 41–42; W2 107, 194).
4. **Maksymalna głębokość nawiasów, długość wyrażenia i liczba argumentów funkcji.** Źródła podają tylko limit wiersza (120 znaków istotnych, G 17) i że liczba argumentów `MAX`/`MIN` jest ograniczona długością wiersza (G 302). Brak limitu zagnieżdżenia. W szczególności nie wiadomo, czy zdanie przypisania może być przenoszone `,-` (G 19: tylko zdania z listami).
5. **Szczegóły funkcji ZAM-41:** kierunek `ENT` dla liczb ujemnych („część całkowita ... bez zaokrąglenia”, G 304), znak `MOD` dla ujemnych (G 303), zakres `ARC` w ćwiartkach (G 302 podaje `[0, 2π)`), zachowanie `PWK` dla ujemnych wobec komunikatu `AP` (dziedzina w G 300 vs błąd w G 386–387), cel funkcji `ABD` (G 314).
6. **Negacja w ZAM-2.** Tekst C1/W2 (hierarchia: negacja razem z sumą) vs gramatyka W2 def. 35–36 (`(-prosty)` tylko w nawiasach, bez poziomu negacji). Wyniki zgodne dla zapisów z nawiasami; zapisy bez nawiasów nierozstrzygnięte w ZAM-2.
7. **Zero ze znakiem w ZAM-2** przy `GDY`: G 85, 87 wprost reguluje porównanie zer o różnych znakach; W2 134 tego nie mówi, a stały przecinek ZAM-2 może nie mieć ujemnego zera. Nieznane.
8. **ZAM-2 `A*B`:** nie określono, co robi maszyna przy ujemnym całkowitym `B`: „ma sens tylko dla B ≥ 0” (W2 108), bez opisu skutku. W ZAM-41 jest błąd `UW` z wartością = podstawa (G 389).
9. **`LOG` w przykładach C1/W2** (`LOG(SIN (X + Y) / PWK (Z)`, `X1 = ALFA + LOG ( SIN (X))`) przy braku `LOG` w tablicy 2: pomyłka autorów czy zapomniana funkcja? Także `TG`/`TNG`, `DIV` i `SKL` między C1, W2 i FA.
10. **JL §8.2.9 „Zbędne nawiasy ... czynią zapis błędnym”** (JL 83) przeczy G 58, C1 43, W2 109; prawdopodobnie błąd druku (skan zniekształcony, `[?]` w pobliżu).
11. **Znaki `[` i `]`.** G używa `[` jako przypisania logicznego i `]` jako „większe”; JL przypisuje je do kodu M-2 (`≡` i `>` w kodzie Ferrantiego) [JL 66–67]. W tablicy KW6 (G Dodatek A) są oddzielne kody dla `[`, `]`, `<`, `>`; jak translator ZAM-41 rozróżnia te znaki w obu kodach, należy do rozdziału o znakach (02).
12. **Wartość końcowa zmiennej kontrolującej `SUM`/`ILN`** (G 305–306) i to, czy inicjalizacja `ILN = 0` w opisie jest błędem druku (wg sensu: 1).
13. **Dzielenie przez zero całkowite** w `MOD`/`DIV`: G 303 ustawia nadmiar i zwraca 0 (bez komunikatu `ZZ`); SB 96 ma błąd translatora 25 „nadmiar lub dzielenie przez zero w wyrażeniu arytmetycznym”, który w G 379 oznacza co innego („przekroczono zakres liczb całkowitych”). Możliwe, że translator ZAM-41/SB oblicza wyrażenia stałe w czasie translacji; źródła tego nie mówią.
14. **Priorytet funkcji vs zmiennych indeksowanych** (poziom 1 w C1/W2/JL/FA) — nie ma sensu rozstrzygać, bo oba są pierwotne, ale G nie ma takiej listy i pozycja „poziom 0” jest tylko interpretacją.
