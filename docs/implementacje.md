# Implementacje współczesne a nasza rekonstrukcja

Ten rozdział porównuje dwie współczesne implementacje SAKO z regułami odtworzonymi ze źródeł historycznych. **To jedyne miejsce, w którym wolno korzystać z analiz implementacji.** Implementacje nie są źródłem wiedzy o języku. Mówią tylko, jak ktoś zrozumiał język. Konwencje cytowania opisuje [README.md](sako/README.md).

Skróty odsyłaczy:

- **[CA §n]** to lokalna analiza kompilatora (`compiler_analysis.md`, poza repozytorium), sekcja n. Numery `l.NNN` to linie `Simple_SAKO_Compiler/compiler.py` podane w tej analizie.
- **[ZI §n]** to lokalna analiza interpretera (`zandberg_interpreter.md`, poza repozytorium), sekcja n. Skróty `L:`, `P:`, `I:`, `A:`, `T:` oznaczają `lexer.js`, `parser.js`, `interpreter.js`, `app.js`, `tutorial_content.js` z `extra_sources/sako-zam41-netlify/`.
- **[G 61]** i podobne to źródła historyczne ([zrodla.md](sako/zrodla.md)), a linki `[02](sako/02-leksyka-znaki-kody.md)` wskazują rozdział, który je omawia.

Ocena w tabelach ma osobną wartość dla każdej implementacji: **A** to Acrimoris, **Z** to netlify/Zandberg. Używam słów: *zgodne*, *rozbieżne*, *brak* (implementacja tego nie ma) i *częściowo*.

---

## 1. Dwie implementacje w skrócie

| | **A: Simple_SAKO_Compiler** | **Z: sako-zam41.netlify.app** |
|---|---|---|
| Autor | Acrimoris (autor też repozytoriów `Everything_about_SAKO`, z których pochodzą nasze źródła) [CA, nagłówek; [zrodla.md](sako/zrodla.md)] | nieznany; w analizie „Zandberg?" (domysł) [ZI, tytuł] |
| Język i technika | Python 3 (`compiler.py`, 3161 linii) tłumaczy SAKO na C, potem `gcc`; pomocnicze `drukuj.c`, `doubles.c` [CA §1.1] | JavaScript w przeglądarce: lekser → parser rekurencyjno-zstępujący → interpreter z licznikiem `pc` [ZI §1] |
| Dialekt | deklaruje „jak najwięcej cech, także z ZAM-2", w kodzie nie rozróżnia dialektów; w praktyce układ ZAM-41 (`KONIEC n`, `GDY BYL NADMIAR`, `GDY KLUCZ`, format `DRUKUJ`) [CA nagłówek, §7] | nazwa wskazuje ZAM-41; składnia mieszana z własnymi wymysłami [ZI §8] |
| Podstawa | podręczniki z repo „Everything_about_SAKO", jednak „basic understanding… I didn't do any research" (README); `doubles.c` cytuje „Gliwice, strona 306 (314)" [CA nagłówek] | prawdopodobnie PDF „ZAM-41 Język oprogramowania SAKO" (`index.html:84`), wykorzystany „powierzchownie" [ZI §9 pkt 1, 7] |
| Zakres | szeroki: ~35 rodzajów zdań, w tym `SKOCZ WEDLUG`, `GDY KLUCZ`, `TABLICA OKTALNA`, bęben, `STRUKTURA`, rozdziały, liczby oktalne, podwójna długość [CA §4.7, §9 pkt 6] | wąski: podstawienie, `GDY`, `SKOCZ DO`, `POWTORZ`, `BLOK`, `CZYTAJ`, `DRUKUJ`, `TEKST`, `LINIA`, `SPACJA`, proste podprogramy [ZI §3] |
| Stan | 123 commity, 2023-12 do 2026-08; brak testów i programów `.sako`; `PODPROGRAM`/`PODSTAW`/`WROC` martwe (wyjątek `TypeError`) [CA nagłówek, §5.3] | działa w przeglądarce, 8 taśm przykładowych; tutorial rozmija się z kodem; błędy parsera i lekserów połykane [ZI §1, §8–9] |

**Uwaga metodologiczna 1: zgodność A z naszymi źródłami nie jest niezależnym potwierdzeniem.** Autor A czerpał z tych samych skanów (Gliwice: nasze G, SB, JL), więc to, że zgadza się z G, świadczy o dobrym przeczytaniu, a nie o prawdzie. Analiza A oznacza wiele rzeczy jako „[ZGADYWANIE]". Część z nich nasze źródła potwierdzają dopiero teraz (w tabeli oznaczone **(pot.)**). Rozbieżność od G jest za to mocnym sygnałem, że implementacja się myli.

**Uwaga metodologiczna 2: Z odbiega od G dużo bardziej niż A.** Wygląda na pisany z pamięci lub z ogólnych wyobrażeń. Autor sam deklaruje w tutorialu rzeczy, których kod nie robi [ZI §8, §9 pkt 6].

---

## 2. Tabela porównawcza

### 2.1. Leksyka

| Temat | Źródła historyczne ZAM-41 | A (Acrimoris) | Z (netlify) | Ocena |
|---|---|---|---|---|
| Komentarze | wiersz od `K)` lub `:`; całość pomijana [G 177] → [02 §5](sako/02-leksyka-znaki-kody.md) | `K)` lub `:` po usunięciu spacji [CA §1.6, l.1967] | `//` do końca wiersza; `K)` brak [ZI §2] | A: zgodne; Z: rozbieżne |
| Zdania opcjonalne `'`/`?` | zdanie z `'`/`?` tłumaczone tylko przy `URUCHAMIANIE` [G 221, 239] → [10 §2.3](sako/10-system-translator.md) | pomijane, chyba że flaga `-ot` (wtedy znaki usuwane) [CA §1.6, l.1976] | brak | A: zgodne (pot.); Z: brak |
| Zdanie = wiersz, przenoszenie list | zdanie zajmuje całe wiersze; przenoszenie `,-` [G 19] → [02 §3, §10](sako/02-leksyka-znaki-kody.md) | jedno zdanie na linię, kontynuacja końcowym `-` po przecinku w 12 zdaniach [CA §1.2, §1.5] | brak separatorów, kilka zdań w wierszu możliwe; `;` wyrzucany [ZI §1] | A: zgodne; Z: rozbieżne |
| `;` | znak niedozwolony w zdaniach [G 296] → [02 §1.1](sako/02-leksyka-znaki-kody.md) | nie waliduje znaków, nieznane linie dają błąd 2 [CA §2.1] | cicho wyrzucany, jak każdy nieznany znak [ZI §1, §2] | A: częściowo; Z: rozbieżne |
| Mnożenie `◊` / `×` | `◊` (kod 59), w drukach `x`/`×` [02 §1.4](sako/02-leksyka-znaki-kody.md) | `×` i `⋄` [CA §1.3] | `◊` i `*`; `×` wycinany [ZI §2] | A: zgodne; Z: rozbieżne |
| `*` | potęga; w prefiksie wiersza wskaźnik zasięgu `POWTORZ` [G 49, 91] → [05 §6.2](sako/05-zdania.md) | potęga; w prefiksie wiersza początek pętli [CA §1.3, §1.4] | `*` to mnożenie, potęga to `^` [ZI §2, §4] | A: zgodne; Z: rozbieżne |
| Relacje `]`, `>` | `]` ≡ `>` (para znaków równoważnych) [G 296] → [02 §1.1](sako/02-leksyka-znaki-kody.md) | `]` traktowane jak `>` [CA §4.4] | `]` to `GREATER`; znaku `>` nie ma w leksykonie [ZI §2, §4] | A: zgodne; Z: częściowo |
| Przypisanie logiczne `[` / `≡` | `[` (kod 14), `≡` w Ferrantim [02 §1.4](sako/02-leksyka-znaki-kody.md) | oba rozpoznawane [CA §4.1] | wycinane jako nieznane znaki [ZI §2] | A: zgodne; Z: brak |
| Znaczące znaki nazw | zmienne i bloki 4, funkcje i podprogramy 3, etykiety 4 [G 32, 42] → [06 §1.2](sako/06-deklaracje-i-pamiec.md) | tak: 4 / 3 / 4 [CA §2.4] | wszystkie znaki znaczące (tutorial twierdzi 4) [ZI §2, §8] | A: zgodne; Z: rozbieżne |
| Etykiety | zaczynają się od cyfry, `)` po niej [G 42] → [02 §4](sako/02-leksyka-znaki-kody.md) | cyfra lub `*` na początku wiersza, 4 znaki [CA §1.4] | tylko liczby + `)`; `parseInt` [ZI §2] | A: zgodne; Z: częściowo |
| `NASTEPNY` | zastępuje etykietę następnego zdania [G 42] | skrót `NAST` wynika z obcięcia etykiet do 4 znaków (`l.996`, `l.1633`) [CA §1.4] | `NASTĘPNY`/`NASTEPNY` [ZI §2] | zgodne oba |
| Wielkość liter, spacje | KW6 ma tylko wielkie litery; składanie do wielkich to zalecenie [02 §1.3, §10](sako/02-leksyka-znaki-kody.md); spacja nieistotna | `upper()`, wszystkie spacje usuwane poza `TEKST`/`TABLICA`/SAS [CA §1.3] | `toUpperCase`; spacje nieistotne, ale `IDŹDO` jako jedno słowo psuje parser [ZI §2] | A: zgodne; Z: częściowo |
| Litery polskie w identyfikatorach | nie istnieją w KW6 [02 §1.3](sako/02-leksyka-znaki-kody.md) | tylko ASCII [CA §1.3] | dozwolone w nazwach i słowach (`CAŁKOWITE`, `NASTĘPNY`) [ZI §2] | A: zgodne; Z: rozbieżne (nadmiar) |
| Kody KW6 | 64 kody, `A`=21, `0`=48, SP=1, NL=58 [G 293] → [02 §7.1](sako/02-leksyka-znaki-kody.md) | tablica KW6 zgodna z naszą; `◊`, CS, DE zastąpione `~`, NUL, DEL [CA §2.2] | brak; `PISZ` używa kodów Unicode [ZI §3] | A: zgodne; Z: brak |
| Kody Ferranti | [02 §7.2](sako/02-leksyka-znaki-kody.md) | własna tablica, cyfra `4` bez kodu (prawdopodobny błąd) [CA §2.2, §9 pkt 36] | brak | A: do sprawdzenia z G 293–295 |

### 2.2. Liczby i arytmetyka

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| Model liczb | słowo 24-bitowe; całkowite ±(2^23−1); ułamkowe zmiennoprzecinkowe, mantysa 38 bitów, wykład. ±255 [G 24–33] → [03 §1.1, §3.1](sako/03-liczby-i-arytmetyka.md) | `int` i `float` 32-bitowe hosta (`gcc -fsingle-precision-constant`) [CA §1.1, §3.2] | `double` JS [ZI §5] | A, Z: rozbieżne (brak modelu) |
| Domyślny typ, `CALKOWITE` | domyślnie ułamkowe; całkowite tylko z `CALKOWITE` [G 33] → [03 §5](sako/03-liczby-i-arytmetyka.md) | domyślnie `float`; `CALKOWITE:` daje `int`; `*T` oznacza tablicę całkowitą i musi poprzedzać `BLOK` [CA §3.1] | flaga „całkowita" na nazwę; `*T` ignorowane [ZI §3, §5] | A: zgodne; Z: częściowo |
| Literał całkowity / ułamkowy | ułamkowy wymaga kropki lub `E`; zapis `E` dozwolony [G 24–25] → [03 §3.1.1](sako/03-liczby-i-arytmetyka.md) | literał trafia do C dosłownie, więc typ wynika z kropki; **wykładnik `E` w wyrażeniach niewspierany** [CA §2.3] | literał bez `.` i `e` jest obcinany `floor` [ZI §3, §5] | A: częściowo; Z: rozbieżne |
| Typ wyniku działań, `/` | `+ - ◊ *`: całkowity tylko dla dwóch całkowitych; `/` zawsze ułamkowy [G 58] → [03 §6.1](sako/03-liczby-i-arytmetyka.md) | `_Generic`: int⊕int=int, inaczej float; `divide` zawsze float [CA §3.1] | brak typowania wyrażeń, `/` zawsze float [ZI §5] | A: zgodne; Z: częściowo |
| Zaokrąglanie przy przypisaniu ułamkowa→całkowita | najpierw zaokrąglenie do całości, `7.5 → 8` [G 62] → [03 §6.3](sako/03-liczby-i-arytmetyka.md) | obcięcie ku zeru (konwersja C), `7.5 → 7`; analiza oznacza jako zgadywanie [CA §3.1] | `Math.floor` [ZI §3, §5] | A, Z: rozbieżne z G 62 |
| `ENT`, `MOD`, `DIV` | `ENT`: część całkowita „bez zaokrąglenia"; `MOD`/`DIV` tylko całkowite [G 303–304] → [03 §6.4](sako/03-liczby-i-arytmetyka.md) | `ENT`=`floor`, `MOD`=`%` języka C, `DIV`=`floor(a/b)` [CA §3.1, §5.1] | `ENT`=`floor`, `MOD`=`%` JS [ZI §4] | A, Z: zgodne co do nazw; ujemne: otwarte ([pytania 1.4](sako/pytania-otwarte.md)) |
| Nadmiar całkowity | wskaźnik; `GDY BYL NADMIAR` zeruje wskaźnik przy skoku [G 103] → [03 §7.1](sako/03-liczby-i-arytmetyka.md) | jedna flaga globalna, włączana **tylko jeśli program zawiera** `GDY BYL NADMIAR`; zerowanie po `goto` to martwy kod [CA §3.2, §4.4, §9 pkt 19] | brak [ZI §3] | A: częściowo (flaga nie jest kasowana); Z: brak |
| Nadmiar ułamkowy | osobny mechanizm, `NIWELUJ NADMIARY` [G 253] → [03 §7.2](sako/03-liczby-i-arytmetyka.md) | `isinf` ustawia tę samą flagę; `NIWELUJ` nieobsługiwane (brak w kodzie i analizie) [CA §3.2] | `NIWELUJ` pomijany jako wiersz nagłówka [ZI §1, §3] | A: rozbieżne; Z: rozpoznane i pominięte |
| Dzielenie przez zero | błąd wykonania `ZZ` [G 390] → [03 §7.3](sako/03-liczby-i-arytmetyka.md) | brak kontroli (float daje `inf`); `MOD` z zerem daje 0 i nadmiar [CA §3.2, §5.1] | wyjątek „BŁĄD ZZ: Dzielenie przez zero" tylko dla `/` [ZI §4] | A: brak; Z: zgodne co do kodu `ZZ` |
| Potęgowanie | łączne **lewostronnie**: `A*B*2 = (A^B)^2`; wykładnik całkowity ujemny błędny [G 49–52] → [03 §6.1](sako/03-liczby-i-arytmetyka.md) | prawostronne (`lbp=rbp=50`), `int^int → (int)pow` [CA §2.5] | prawostronne, `^` [ZI §4] | A, Z: rozbieżne |
| Podwójna długość | `DOD ODD MND DZD ABD IKD IDK CZD DRD`, 84 bity [G Dod. B] → [03 §8](sako/03-liczby-i-arytmetyka.md) | dwa `float` jako C `double`; `CZD` niedokończone [CA §3.3, §9 pkt 39] | brak | A: rozbieżne w reprezentacji; Z: brak |
| Liczby oktalne i słowa logiczne | `[`, `+`/`×`/`*`/`-` jako operacje bitowe [04 §5.2](sako/04-wyrazenia.md), [03 §4](sako/03-liczby-i-arytmetyka.md) | `X [ wyr`: `+`=OR, `×`=AND, `*`=obrót, `-`=NOT na 32 bitach hosta, grupy po 2 cyfry [CA §2.5, §9 pkt 42] | brak | A: częściowo (szerokość hosta); Z: brak |

### 2.3. Wyrażenia i funkcje

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| Priorytety | `*` > `◊` > `/` > `-` > `+`; `A◊B/C◊D = (A◊B)/(C◊D)`; `a+b-c = a+(b-c)` [G 51–58] → [04 §2.2](sako/04-wyrazenia.md) | tak samo: `/` słabsze od `×`, `-` słabsze od `/` (analiza uważała to za dziwne) [CA §2.5] | `* /` na jednym poziomie, `+ -` na jednym: `A/B*C=(A/B)*C` [ZI §4, §8] | A: zgodne (pot.); Z: rozbieżne |
| Minus jednoargumentowy | G: znak obejmuje całe wyrażenie po nim, `-2-3 = -(2-3)`; W2: tylko pierwszy iloraz [G 57; W2 194] → [04 §2.4a](sako/04-wyrazenia.md) | prefiks słabszy od `*`, mocniejszy od `×`: `-2-3 = (-2)-3` [CA §2.5] | ściślejszy niż `^`: `-2^2 = 4` [ZI §4] | A: jak W2 (nie jak G); Z: rozbieżne |
| Funkcje języka | lista G Dod. B: `SIN COS TG ASN ACS ATG ARC PWK PWS LN EXP MAX MIN MOD DIV SGN ABS ENT SUM ILN ELM ADR CCC…` [G 298–324] → [04 §4.1](sako/04-wyrazenia.md) | prawie cała lista; `ARC`=`atan2` w [0,2π), `SGN(X,Y)=|X|·sgn Y`, `SUM`/`ILN` od `Y` do 0 (wszystkie zgodne z G 302–306 **(pot.)**); `MAX`/`MIN` tylko dwuargumentowe; `ADR` tożsamość; `CCC` niedokończone [CA §5.1] | `SIN COS TG ASN ACS ATG PWK PWS LN EXP ABS ENT DIV MOD`; `SUM ILN DOL ODL SIL MAX` w parserze bez implementacji; brak `ARC`, `SGN`, `MIN`; tutorial podaje nieistniejące `ASIN`, `LOG`, `ZNAK` [ZI §4] | A: zgodne, z lukami; Z: częściowo |
| Funkcje bez efektu w A | podprogramy biblioteczne (taśmy, urządzenia) [G, Część III] | wywołania `(…)=NAZWA(…)` spoza listy podwójnej długości **cicho pomijane** [CA §5.2, §9 pkt 12] | wywołanie jako zdanie ignorowane [ZI §3] | oba: brak |

### 2.4. Zdania sterujące

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| `GDY`: relacje | `>`/`]` i `=`; nie ma „mniejsze" [G 85, 87] → [04 §6.1](sako/04-wyrazenia.md) | tylko `=` i `>` (`]`); `GDY` bez `INACZEJ` nieobsługiwane [CA §4.4] | `=` i `>`; `INACZEJ` obowiązkowe [ZI §3] | zgodne oba |
| `GDY`: równość ułamkowych | bez tolerancji, może nigdy nie zajść [G 87] | `==` na `float` [CA §4.4] | `===` na `double` [ZI §5] | zgodne oba |
| `GDY`: operator zgubiony | (nie dotyczy) | błąd 2 | cicho przyjmuje `=` po wycięciu `[`, `#` [ZI §3] | Z: błąd |
| `GDY KLUCZ` | klucze operatora; `KLUCZE` w czołówce → [05 §8](sako/05-zdania.md) | tablica `keys[36]`, ustawiana flagą `-k`; klucz 35 nieosiągalny [CA §4.4, §9 pkt 35] | brak | A: częściowo; Z: brak |
| `GDY BYL NADMIAR` | zob. 2.2 | zob. 2.2 | brak | zob. 2.2 |
| `SKOCZ DO` | do etykiety → [05 §3](sako/05-zdania.md) | `goto`; `NAST` pomija skok [CA §4.3] | jedyny skok [ZI §3] | zgodne oba |
| `SKOCZ WEDLUG` | numeracja od 0; poza zakresem nieokreślone [G 89] → [05 §5](sako/05-zdania.md) | `switch` od 0; `NAST` to `break`; poza zakresem brak skoku; zmienna wklejana dosłownie, `float` nie skompiluje się [CA §4.3, §9 pkt 8] | brak | A: zgodne; Z: brak |
| `POWTORZ`: wskaźniki | `*)` stoi wcześniej, `POWTORZ` łączy się z najbliższym niesparowanym (stos); `OD α` nieistotne w ZAM-41 [G 90–92] → [05 §6.2](sako/05-zdania.md) | stos LIFO gwiazdek; nazwa po `OD` ignorowana; błędy 10 i 26 przy braku pary **(pot.)** [CA §4.5] | liczba gwiazdek to tylko identyfikator pary; `POWTORZ` szuka przodem „swojego" znacznika; nie obsługuje kilku pętli kończonych na jednym zdaniu [ZI §3 „Pętle i gwiazdki"] | A: zgodne; Z: rozbieżne |
| `POWTORZ`: semantyka | test **po** ciele; ciało co najmniej raz; całkowite: koniec gdy `i = l`; ułamkowe: gdy `|k/2| > |i−l|`; `k`, `l` liczone co iterację; zmienna po pętli = ostatnia użyta wartość [G 93–97] → [05 §6.4](sako/05-zdania.md) | dokładnie tak (`!=`, „pół kroku"), co analiza uznała za domysły **(pot.)** [CA §4.5, §9 pkt 4] | test `<= koniec` (kierunek z znaku kroku); **start poza zakresem daje 0 przebiegów**; wyjście skokiem zostawia wpis na stosie [ZI §3] | A: zgodne; Z: rozbieżne |
| `STOP` | etykieta obowiązkowa; wznowienie od niej tylko po `LIKWIDUJ STOP` [G 107] → [05 §9](sako/05-zdania.md) | `return 0`; z `-es` czeka na klawisz i skacze do etykiety [CA §4.3] | `STOP NASTĘPNY` kończy; etykieta ignorowana [ZI §3] | A: częściowo; Z: częściowo |
| `KONIEC n` | `n` = rozdział startowy [G 219] → [05 §10](sako/05-zdania.md) | tak, choć analiza uznała to za domysł **(pot.)**; brak `KONIEC` to błąd 5 [CA §1.7, §1.1] | `n` zapamiętane, nieużyte; kod po `KONIEC` ignorowany [ZI §3] | A: zgodne; Z: częściowo |

### 2.5. Deklaracje i pamięć

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| `BLOK (n)` | n+1 elementów, indeksy od 0 [G 35, 66] → [06 §3.2](sako/06-deklaracje-i-pamiec.md) | wymiar = maks. indeks, rozmiar d+1, od 0; błąd 21 powyżej 2^32−1 [CA §3.4] | `BLOK(N)` daje 0..N, ale tutorial mówi `0..N−1` [ZI §4] | A: zgodne; Z: zgodne w kodzie |
| Układ w pamięci i zakresy | wierszami; **brak kontroli** zakresu, indeks wychodzący trafia w sąsiada [G 70] → [06 §3.6, §3.8](sako/06-deklaracje-i-pamiec.md) | arytmetyka wskaźników, rząd po rzędzie, brak kontroli [CA §3.4] (zgodne także z aliasingiem z G 70) | `Map` klucza `"i,j"`: brak aliasingu, nieistniejący element = 0 [ZI §3] | A: zgodne; Z: rozbieżne |
| Wymiary wyrażeniem | `BLOK`: stałe; `STRUKTURA`: wyrażenia całkowite [G 79] → [06 §3.4, §5.2](sako/06-deklaracje-i-pamiec.md) | `BLOK`: stałe liczone `eval`; `STRUKTURA`: wyrażenia [CA §3.4] | wyrażenia w obu [ZI §3] | A: zgodne; Z: częściowo |
| `TABLICA` | dane z komentarzami od litery do `=`, `:`, NL; kończy `*` [G 73–75] → [06 §4](sako/06-deklaracje-i-pamiec.md) | tak, komentarz kończą tylko `:` i `=` (nie NL); liczba stałych musi równać się rozmiarowi [CA §3.4] | brak | A: częściowo; Z: brak |
| `TABLICA OKTALNA` | stałe oktalne z kropkami [06 §4.4](sako/06-deklaracje-i-pamiec.md) | tak, kropki usuwane; cyfra 8/9 to błąd 36 [CA §3.4] | brak | A: zgodne; Z: brak |
| `STRUKTURA` | zmienia zakresy w czasie wykonania, nie rezerwuje pamięci [G 79–80] → [06 §5](sako/06-deklaracje-i-pamiec.md) | zmienia metadane indeksowania, nie realokuje [CA §3.4] | alias `BLOK` [ZI §3] | A: zgodne; Z: rozbieżne |
| Wartość niezainicjowana | „przypadkowa" [G 58] → [pytania 5.1](sako/pytania-otwarte.md) | niezainicjowany obiekt C | zero [ZI §3] | brak informacji |
| Cały blok `*A`, `ELM` | `*A` w `CZYTAJ`, `DRUKUJ WIERSZ`, funkcja `ELM` [06 §3.9](sako/06-deklaracje-i-pamiec.md) | `A` bez indeksu to element 0; `ELM` = rozmiar [CA §3.4] | `*NAZ` to referencja tablicy; `ELM` brak [ZI §3] | A: zgodne; Z: częściowo |

### 2.6. Podprogramy i rozdziały

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| `PODPROGRAM` | nagłówek `(wyniki)=NAZ(arg)`; pamięć statyczna; rekurencja nie przewidziana [G 181–196] → [08 §2, §4.8](sako/08-podprogramy-i-rozdzialy.md) | rozpoznawane, **bez generowania kodu**; sam parser rzuca `TypeError` [CA §5.3] | nagłówek jak w G; wywołanie w wyrażeniu i `(Y)=NAZ(a)`; rekurencja wywołań JS [ZI §3] | A: brak; Z: częściowo |
| `WROC` | wiele `WROC` w jednym podprogramie, na końcu i w środku [G 191] → [08 §3.4](sako/08-podprogramy-i-rozdzialy.md) | brak | ciało kończy się na **pierwszym** `WROC`; reszta „wycieka" do programu głównego [ZI §3] | A: brak; Z: błąd |
| Skok w podprogramie | zwykły skok do etykiety [G 197] | brak | `pc++` bezwarunkowe: `GDY`/`SKOCZ` przeskakuje o jedno zdanie za daleko [ZI §1] | Z: błąd |
| `PODSTAW` | zapamiętuje argumenty bez wywołania; kropka = nie podstawiaj; argument z wywołania **zastępuje** podstawiony [G 189–190] → [08 §3.3](sako/08-podprogramy-i-rozdzialy.md) | brak | zapamiętuje wartości (policzone w momencie `PODSTAW`), kropka pomija, ale podstawione **mają pierwszeństwo** nad argumentami wywołania [ZI §3] | A: brak; Z: częściowo (odwrócony priorytet) |
| Argumenty pozycyjnie, bez konwersji typów | [G 181] → [08 §4.1](sako/08-podprogramy-i-rozdzialy.md) | brak | tylko `*A` jako referencja tablicy; liczby przez wartość, typ „całkowite" przez `floor` [ZI §3] | Z: częściowo |
| Wartość funkcji `n( ) = a` | [G 207–209] → [08 §5.1](sako/08-podprogramy-i-rozdzialy.md) | brak | `SH() = …` → ukryta zmienna `__result__` [ZI §3] | Z: zgodne |
| Zmienne wspólne z programem głównym | brak zmiennych globalnych; deklaracje osobno → [08 §4.6](sako/08-podprogramy-i-rozdzialy.md) | brak | odczyt zmiennych globalnych dozwolony, zapis lokalny [ZI §3] | Z: rozbieżne |
| `ROZDZIAL` | numer 0–32000; deklaracje i etykiety tracą ważność [G 212] → [08 §6.2](sako/08-podprogramy-i-rozdzialy.md) | **nazwa** do 5 znaków (styl ZAM-2/C1); zmienne lokalne funkcji C; brak wspólnego układu pamięci [CA §1.7, §4.2] | brak [ZI §3] | A: częściowo; Z: brak |
| `IDZ DO ROZDZIALU`, `KONIEC ROZDZIALU` | zdanie `KONIEC ROZDZIALU` pomijane [G 326]; `IDZ DO ROZDZIALU` → [08 §6.4–6.5](sako/08-podprogramy-i-rozdzialy.md) | `return rozdzial_X()`; `KONIEC ROZDZIALU` ignorowane zgodnie z G 326 **(pot.)** [CA §1.6, §1.7] | brak; `IDŹ` to alias `SKOCZ` [ZI §2] | A: zgodne; Z: brak |
| Zdania skali (`USTAW SKALE`, `SKALA`) | rozpoznawane i pomijane jak komentarz [G 326–327] → [02 §5](sako/02-leksyka-znaki-kody.md) | ignorowane **(pot.)** [CA §1.6] | brak | A: zgodne; Z: brak |

### 2.7. Wejście i wyjście

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| `DRUKUJ (a1)` | pole `a1+1`, spacja zamiast `+`; zbyt wąskie pole rozszerza się [G 111–112] → [07 §2.2](sako/07-wejscie-wyjscie.md) | `" %Id"` dla ≥0, `"%Id"` dla ujemnych; I>50 daje 50 [CA §6.1] | zawsze znak `+`/`-` przed cyframi; `floor` dla ujemnych niecałkowitych [ZI §6] | A: zgodne; Z: rozbieżne |
| `DRUKUJ (a1,a2)` | `+`/`-` zawsze, `a1+a2+2` pól; za duża liczba przechodzi na `E+1␣` [G 113–114] → [07 §2.3](sako/07-wejscie-wyjscie.md) | `%+w.Jf`; przy przepełnieniu `%E ` stylem C (`+2.37E+01␣`: wykładnik dwucyfrowy) [CA §6.1] | `(m.n)` parsowane jako jedna liczba i dzielone po `.` (błąd dla `(8.10)`); zaokrąglenie z przeniesieniem gubione [ZI §6] | A: zgodne w polu, rozbieżne w wykładniku; Z: błędne |
| `DRUKUJ (a1,a2,a3)` | `a3` = liczba cyfr znaczących, pole wykładnika 4 znaki [G 115–117] → [07 §2.4](sako/07-wejscie-wyjscie.md) | `K` interpretowane jako przesunięcie mantysy `10^(K−2)`; `I` ignorowane [CA §6.1] | praktycznie nieosiągalne [ZI §6] | A: rozbieżne; Z: brak |
| Wybór formatu | decyduje liczba parametrów, nie typ zmiennej [G 111–116] | tak (liczba argumentów); poleganie na ABI x86-64 [CA §6.1] | liczba elementów formatu | zgodne oba |
| `DRUKUJ WIERSZ`, `CZYTAJ WIERSZ` | tylko bloki całkowite, kody KW6, do `NL` [G 127] → [07 §3.6, §4.4](sako/07-wejscie-wyjscie.md) | tak, przez tablicę kodowania KW6/ASCII/Ferranti; błąd 30 dla bloku ułamkowego [CA §6.3, §2.2] | brak; zamiast tego `PISZ : n` drukuje znak Unicode (nie ma w G) [ZI §3, §8] | A: zgodne; Z: rozbieżne |
| `CZYTAJ` | dane w osobnym strumieniu; blok kończy wiersz `*`; komentarze w danych [G 130] → [07 §4.2](sako/07-wejscie-wyjscie.md) | linia na zmienną; po `:`/`=` jak komentarz; `*T` do linii `*`; **spacje w liczbie sklejane** (`1 000`); brak kontroli rozmiaru [CA §6.3] | wiersz od litery to `NAZWA = liczba`; `*` kończy blok; brak danych daje błąd [ZI §3] | A: częściowo; Z: częściowo |
| `TEKST` | następny wiersz, nieistotne znaki z brzegów obcięte, wnętrze zachowane [G 123] → [07 §3.4](sako/07-wejscie-wyjscie.md) | następna linia po `strip()`, wielkość liter zachowana; bez escapowania `"` i `\` [CA §4.6, §9 pkt 32] | tekst **odtwarzany z tokenów**: wielkie litery, `:`, `=`, `+` oddzielone spacjami, brak znaków spoza leksykonu [ZI §6] | A: zgodne; Z: rozbieżne |
| `TEKST WIERSZY n` | → [07 §3.5](sako/07-wejscie-wyjscie.md) | tak [CA §4.6] | brak | A: zgodne; Z: brak |
| `LINIA`, `SPACJA` | brak parametru = 1; `LINIA 0` = CR; `SPACJA w` wyrażenie [G 118–121] → [07 §3.1–3.2](sako/07-wejscie-wyjscie.md) | tak, w tym `LINIA 0` jako `\r` **(pot.)** [CA §4.6] | parametr obowiązkowy i literalny; `LINIA 0` nieopisane [ZI §3] | A: zgodne; Z: rozbieżne |
| `STRONA` | [07 §3.3](sako/07-wejscie-wyjscie.md) | `\f` [CA §4.6] | brak | A: zgodne; Z: brak |

### 2.8. Bęben, taśmy, czołówka, błędy

| Temat | Źródła historyczne ZAM-41 | A | Z | Ocena |
|---|---|---|---|---|
| `PISZ NA BEBEN` / `CZYTAJ Z BEBNA` | adres = słowo krótkie; zmienna całkowita 1 miejsce, ułamkowa 2 [G 152–153] → [09 §1.3](sako/09-beben-tasmy.md) | bęben to plik `drum.txt`, adres = numer linii; `int` i `float` zajmują po jednej linii; zapis `%f` z 6 miejscami (utrata precyzji). Autor zna rozbieżność (TODO l.1673) [CA §6.4] | brak | A: częściowo; Z: brak |
| Taśmy magnetyczne | `OTWORZ`, `ZAPISZ`, `POBIERZ`… [G 160–173] → [09 §2](sako/09-beben-tasmy.md) | nieobsługiwane [CA §5.2] | brak | oba: brak |
| Czołówka translatora | zdania `TRANSLACJA`, `PROBLEM`, `NIWELUJ NADMIARY`, `KLUCZE`… [G 234–253] → [10 §2](sako/10-system-translator.md) | brak (poza flagami wiersza poleceń `-k`, `-io`) [CA §1.1, §4.4] | wiersze `TRANSLACJA`, `WYJSCIE`, `PROBLEM`, `NIWELUJ` pomijane bez interpretacji [ZI §1] | A: brak; Z: pominięte |
| Format błędu translacji | `etykieta nr_wiersza BLAD n nazwa` (`POCZ`, `GLOW`), wiersz liczony od etykiety [G 377] → [10 §3.1](sako/10-system-translator.md) | dokładnie ten format; numery 2, 5, 8, 10, 21, 78 pasują do G 378–382 **(pot.)**; błędy `transpile()` w innym formacie [CA §1.1] | wyjątki „at line N"; część błędów połykana [ZI §1] | A: zgodne; Z: rozbieżne |
| Błędy wykonania (Dodatek H) | `ZZ`, `ZN`, `ZP`, `IL`, `BK`… [G 386–390] → [10 §3.2](sako/10-system-translator.md) | brak | tylko `ZZ` dla `/` [ZI §4] | A: brak; Z: ledwie |
| `JEZYK SAS` | wstawki w SAS [G 339] → [13](sako/13-wstawki-sas.md) | treść wklejana do `__asm__` C (nie SAS) [CA §4.2] | brak | A: rozbieżne; Z: brak |

---

## 3. Co implementacje mogą podpowiedzieć do pytań otwartych

**Uwaga: to są domysły autorów, a nie źródła.** Nie wolno ich używać do rozstrzygania pytań, a jedynie do zorientowania się, jak drugi czytelnik rozumie ten sam tekst. W kilku przypadkach A czytał G identycznie jak my, ale **z tego samego skanu**, więc to nie dowód.

| Pytanie ([pytania-otwarte.md](sako/pytania-otwarte.md)) | Co robią implementacje | Wartość podpowiedzi |
|---|---|---|
| 1.3 zaokrąglanie ujemnych połówek | A: obcięcie, Z: `floor`; obie sprzeczne z G 62 (`7.5 → 8`) | żadna; to przykład błędnego czytania |
| 1.4 `ENT` dla ujemnych | A i Z: `floor`, bez związku z KO 72 (obcięcie ku zeru) [CA §3.1; ZI §5] | słaba: tak czyta „entier" ktoś ze znajomością matematyki, nie źródeł. Zostajemy przy hipotezie obcięcia, ale `floor` to jej jedyny konkurent |
| 1.5 dzielenie przez zero | Z: błąd `ZZ` zawsze [ZI §4] | zgodna z naszą decyzją (`ZZ`), bez nowego dowodu |
| 2.1 wiązanie minusa | A: jak W2 (`(-2)-3`); Z: ściślej niż `^` | żadna; nie wynika z G |
| 2.2 jeden czy dwa poziomy `◊` i `/` | A: dwa poziomy zgodne z G [CA §2.5]; Z: jeden | A to ta sama lektura G co nasza, nie dowód |
| 2.4 `ARC`, `SUM`/`ILN` | A: `ARC` w [0,2π), `SUM` od `Y` w dół do 0 [CA §5.1] | lektura G 302–306, zgodna z naszą |
| 3.2 kolejność inicjalizacji przy wspólnym `**)` | A: początki pętli stos LIFO, zewnętrzna pierwsza [CA §1.4] | potwierdza naszą decyzję, nie rozstrzyga |
| 3.3 zakres `SKOCZ WEDLUG` | A: `switch` 0..n, poza zakresem brak skoku [CA §4.3] | słaba (wybór arbitralny) |
| 3.5 `STOP etykieta` | A: zatrzymanie i wznowienie od etykiety (`-es`) [CA §4.3] | zgodna z JL 92–93 i W2 136, które już mamy |
| 4.5 dane `CZYTAJ`: `B = 7.3`, `1 000` | A i Z: `NAZWA = liczba` w danych ustawia wartość **według pozycji**, nie nazwy [CA §6.3; ZI §3]. A skleja spacje w liczbie | pierwsza część zgodna z G 130; druga sprzeczna z „spacja nie może wystąpić między cyframi" |
| 4.3 `DRUKUJ (0,3): 0.02` | A drukuje `+2.000E-02` (C), G pokazuje `+.020` | żadna; A nie obsługuje przypadku `a1=0` |
| 5.2 `STRUKTURA`, 5.3 zakresy indeksów | A: tylko zmiana metadanych, brak kontroli zakresów [CA §3.4] | zgodne z G 70, 79–80, bez nowej informacji |
| 6.1 rekurencja | Z pozwala (rekurencja JS), ale jego przykład nie działa [ZI §7]; A brak | żadna |
| 7 bęben: rozmiar `int` vs `float` | A: TODO „size discrepancy" [CA §7] | autor A wie, że w oryginale rozmiary się różnią; potwierdza G 153 |
| 8.1 format błędów | A odtwarza format G 377 z numerami 2, 5, 8, 10, 21, 78 [CA §1.1] | ten sam skan |
| 9.2 `'`/`?`, `]`/`>` | A traktuje jako pary [CA §1.6, §4.4] | ten sam skan |

Nie znaleziono w żadnej implementacji odpowiedzi na pytania o zaokrąglanie mantysy (1.1), wartość po nadmiarze (1.2), formaty `DRUKUJ` z `a3 > 12` (4.6), ani na te, które dotyczą maszyny. Żadna nie modeluje 24-bitowego słowa.

---

## 4. Wnioski dla naszego interpretera

### 4.1. Czego unikać

Błędy z podziałem na źródło. Wszystkie są sprzeczne z regułami w rozdziałach 02–10.

**A (Acrimoris)**

1. **Typy i zakresy z hosta.** `float`/`int` 32-bitowe, `printf` z `%f`, UB przy niezgodnych `va_arg` [CA §3.2, §6.1] to fundament do wymiany: interpreter potrzebuje własnego modelu liczb (24-bitowy `int`, ułamkowe 38-bitowa mantysa, [03](sako/03-liczby-i-arytmetyka.md)).
2. **Dopasowywanie zdań przez `startswith` po usunięciu spacji, kolejność sprawdzania ma znaczenie** [CA §1.3, §2.4, §7]. Efekt: zmienna `GDYN` nierozpoznana jako przypisanie. Lepiej lekser sterowany parserem ([02 §10](sako/02-leksyka-znaki-kody.md)).
3. **Cichy `continue` w nieznanych sytuacjach** (`SUBROUTINECALL`, `PODSTAW`) [CA §5.2, §9 pkt 12]. W interpreterze nieobsługiwane zdanie ma kończyć się jawnym błędem.
4. **Jedna globalna flaga nadmiaru z martwym kasowaniem** [CA §9 pkt 19]. Reguły G 103–104: zerowanie wskaźnika przy skoku.
5. **Format `DRUKUJ` ze znaków C**: wykładnik dwucyfrowy zamiast pola 4-znakowego, `I` ignorowane w trybie trzech argumentów, `a1 = 0` rozwiązane przez przejście na `E` [CA §6.1]. Trzeba implementować algorytm z [07 §2](sako/07-wejscie-wyjscie.md) niezależnie od `printf`.
6. **Konwersje przy przypisaniu przez rzutowanie C** (obcięcie) [CA §3.1]. Wymagane zaokrąglenie do całości (G 62).
7. **Rozdziały jako osobne funkcje ze zmiennymi lokalnymi** [CA §1.7]. G 215–216 opisuje wspólny układ pamięci bloków, więc wartości bloków mają przeżyć przejście do innego rozdziału.
8. **Potęga prawostronna** [CA §2.5]. G: lewostronna.
9. **Tablica ASCII/KW6 uzależniona od `DOUBLES`**, niezakończone bufory w `CZD` [CA §2.2, §9 pkt 37–38]: ogólnie, tablice kodów trzymać osobno.

**Z (netlify)**

1. **`*` jako mnożenie, `^` jako potęga** [ZI §4]. Oba znaki mają inną rolę w SAKO.
2. **Wyrzucanie nieznanych znaków i cicha domyślna relacja `=`** [ZI §2, §3]. Powinien być błąd składni (błąd 2, [10 §3.1](sako/10-system-translator.md)).
3. **`TEKST` odtwarzany z tokenów** [ZI §6]. Trzeba brać surowy następny wiersz.
4. **`DRUKUJ (m.n)` dzielone po `.` z `toString`** [ZI §6]. Lekser nie może scalać `(8,10)` do liczby; format to lista wyrażeń rozdzielona przecinkami.
5. **Test pętli „`<= koniec`"** [ZI §3]. G: test równości po ciele, ciało co najmniej raz.
6. **Dwa osobne wykonawcy zdań (program główny z `pc`, podprogram z pętlą)** i bezwarunkowe `pc++` w drugim [ZI §1]. Jeden wykonawca z ramkami wywołań.
7. **`WROC` kończące ciało na pierwszym wystąpieniu** [ZI §3]. Podprogram trwa do następnego `PODPROGRAM`, `ROZDZIAL` lub `KONIEC` ([05 §10](sako/05-zdania.md)).
8. **Znacznik pętli jako liczba pary** [ZI §3]. Stos nawiasowy z G 90–92.
9. **`PODSTAW` z pierwszeństwem nad argumentami wywołania** [ZI §3]. Argument z wywołania zastępuje podstawiony ([08 §3.3](sako/08-podprogramy-i-rozdzialy.md)).
10. **Tutorial niezgodny z kodem** [ZI §8–9]. Dokumentację interpretera pisać z testów, nie odwrotnie.
11. **Brak limitu kroków i oddawanie sterowania tylko w pętli głównej** [ZI §1]. W interpreterze przeglądarkowym limit kroków i `yield` także w podprogramach.

### 4.2. Co można przejąć

| Pomysł | Skąd | Uwagi |
|---|---|---|
| Tablica KW6 z 64 kodami | [CA §2.2] | zgadza się z [02 §7.1](sako/02-leksyka-znaki-kody.md); może służyć jako test krzyżowy. Ferranti: sprawdzić względem G 293–295 przed użyciem |
| Format błędu translacji (`POCZ`, licznik od etykiety, `GLOW`) | [CA §1.1] | zgodny z [10 §3.1](sako/10-system-translator.md), numer błędu z naszej tabeli, nie z implementacji |
| Stos pętli LIFO ze skrótem `**1ASD)` | [CA §1.4, §4.5] | zgodne z G 91, 94 |
| Wartości testowe `drukuj()` | [CA §8] | po filtrze: **(3):5, (1):-4, (1):-1234, (3,2):24.789, (3,2):-1.744, (1,2):23.7, (1,2):9.995 (dla A wynik `+1.00E+01`)**. Wykładnik w G to `E+1␣`, więc oczekiwane wydruki trzeba policzyć według [07 §2.3](sako/07-wejscie-wyjscie.md), nie z implementacji. Pomijamy `(0):5` i `(0,3):0.02` (A odbiega od G) |
| Flaga wiersza poleceń do kluczy (`-k`) | [CA §4.4] | wygodny sposób symulacji `GDY KLUCZ` |
| Tablica `encoding[]` odwrócona wyszukiwaniem liniowym | [CA §2.2] | zbędna, jeśli kody trzymamy w tablicy dwukierunkowej |
| Programy przykładowe z netlify | [ZI §7]; pliki w `extra_sources/sako-zam41-netlify/tapes/` | patrz niżej |

**Taśmy z netlify jako dodatkowe testy.** Osiem programów (`kwadrat`, `max3`, `suma`, `petla`, `silnia`, `sinh`, `cezar`, `kolo`) może poszerzyć korpus [tests/from-books/](../tests/from-books/README.md), ale **żaden nie ma oczekiwanego wyniku z maszyny**, więc to programy dymne, nie wzorce. Przed użyciem każdy wymaga przepisania:

- zamiana `//` na `K)`, `*` (mnożenie) na `◊`, `^` na `*` (`kwadrat`, `kolo`, `petla`);
- `DRUKUJ (5.4)` to w SAKO format z jednym liczbowym parametrem 5,4 (błąd); trzeba `DRUKUJ (5,4)` (`kolo`, `kwadrat`, `petla`, `suma`, `max3`);
- polskie litery w słowach kluczowych (`CAŁKOWITE`, `NASTĘPNY`) do ASCII;
- `PISZ : n` (`cezar`) nie istnieje w SAKO; przerobić na `DRUKUJ WIERSZ` z blokiem kodów KW6 albo odrzucić;
- `STOP NASTĘPNY` i `KONIEC:0` są zgodne ze składnią [05 §9–10](sako/05-zdania.md).

Najbardziej wartościowe są `max3`, `silnia`, `suma` i `sinh` (pętla `GDY`, `BLOK`, funkcja z `SH() = …`), bo po przepisaniu są poprawnym SAKO. `silnia` i `suma` mają przewidywalny wynik (120 i suma danych), więc zbliżają się do testu z oczekiwaniem; reszta daje tylko „nie wywala się".

### 4.3. Kolejność prac

1. Nie czerpać z implementacji reguł, tylko z [rozdziałów 02–11](sako/README.md).
2. Przy każdej rozbieżności w tabeli §2, gdzie A i G się zgadzają, oznaczać regułę w specyfikacji jako zgodną z G, ale nie dopisywać „potwierdzone przez A".
3. Rozbieżności pozostawić w testach jako „oczekiwane różnice" (np. `A/B◊C`, `7.5 → 8`, `DRUKUJ (3)` dla 5), by po porównaniu z korpusem JL ([tests/from-books/](../tests/from-books/README.md)) wyłapać przypadki, w których maszyna pokazuje inną wartość.
