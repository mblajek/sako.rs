# 09. Pamięć bębnowa i taśmy magnetyczne

Rozdział opisuje zdania współpracy z pamięciami pomocniczymi: bęben (`PISZ NA BEBEN`, `CZYTAJ Z BEBNA`) i taśmy magnetyczne (`OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN`) wraz z funkcjami `CHR` i `BTM` oraz błędami wykonania. Źródło główne: **G** PDF 152–173 (opis), 307 (Dodatek B), 327 (Dodatek C), 389–390 (Dodatek H). Maszyna: **KO** PDF 31–34, 117–122. Przykłady bębna: **JL** 102–103, **W2** 152–154 i 59–63, 83–84.

**Dialekty.** Bęben jest w ZAM-41 i ZAM-2. **Zdania taśmowe istnieją tylko w ZAM-41** [pewne]: W2 i C1 nie mają żadnego zdania do taśm magnetycznych (W2 5. rozdz. „Rozkazy współpracy z bębnem" kończy się na bębnie, [W2 152–154]; G Dodatek C mówi wprost, że „wprowadzono dodatkowe zdania dotyczące współpracy z taśmami magnetycznymi” [G 325]). Mińsk-22 pomijam.

Odsyłacze: bloki i adresy słów krótkich → [06](06-deklaracje-i-pamiec.md); `CZYTAJ`/`DRUKUJ` → [07](07-wejscie-wyjscie.md); rozdziały i przekazywanie danych przez pamięć pomocniczą → [08](08-podprogramy-i-rozdzialy.md); gramatyka → [11](11-gramatyka.md); czołówka (`BEBEN`, `WYMAGANY BEBEN`, `MINIMALIZUJ`, `ZAPISZ`/`POBIERZ` w czołówce, `LIKWIDUJ STOP`) → `10-system-translator.md`.

---

## 1. Pamięć bębnowa

### 1.1. Model pamięci

- **ZAM-41** [pewne]: bęben to ciąg *słów krótkich* (24 bity) numerowanych od 0; numer = *adres bębnowy*. „Pojemność bębna jest zmienna, zależy od: wersji systemu operacyjnego, długości programu wynikowego i organizacji programu.” [G 152]
- Sprzęt: bęben ma 128 ścieżek po 256 lub 512 słów (32k lub 64k), adresy 0–32767 na jeden bęben, obrót 40 ms (średni czas oczekiwania 20 ms), ok. 156 µs na słowo; transfer odbywa się blokami od dowolnego słowa o dowolnej długości [KO 31]. Grupy ścieżek mają blokadę zapisu kluczem [KO 32]. Wydruki JL pokazują `BEB = 42384` [JL 107 i nast.], czyli bębna jest więcej niż 32k; pojemność zależy od zestawu.
- Wniosek [wniosek]: dla interpretera bęben to po prostu tablica słów 24-bitowych o pojemności ustawianej parametrem (domyślnie np. ok. 40 tys.), a nie model ścieżek.

### 1.2. Rozmieszczenie programu wynikowego na bębnie

Program wynikowy i słowniki leżą na bębnie od końca pojemności, a „reszta pamięci bębnowej, począwszy od zera, aż do najbliższego rozdziału”, jest „wykorzystywana podczas translacji następnych rozdziałów, a po zakończeniu translacji, może być wykorzystana przez program wynikowy (patrz PISZ NA BEBEN OD)” [G 240]. Rys. 1 [G 241]: od adresu 0 do `w` — „bęben do wykorzystania przez program wynikowy”; od `w` w górę słowniki i rozdziały w kolejności 3, 2, 1; na końcu sekcja startowa (do `k`). Zdanie czołówki `BEBEN : k` skraca obszar od końca; zawartość od adresu `k` nie ulega zmianie [G 242]. Konsekwencja [wniosek]: zapis programisty powyżej `w` niszczy kod rozdziałów; źródło nie mówi o żadnej kontroli (patrz § 1.5).

W ZAM-2 miejsce na bębnie „od końca zajęta jest przez sam program”; po wprowadzeniu programu maszyna wypisuje, ile miejsca zostało [W2 205, przypis 8: liczba jest „podwojoną liczbą miejsc”].

### 1.3. `PISZ NA BEBEN`

Postać [G 152]:

```
PISZ NA BEBEN OD a : b1, b2,...,bn
```

`a` — wyrażenie arytmetyczne całkowite (adres bębnowy, słowo krótkie); `bi` — nazwy zmiennych prostych lub nazwy bloków poprzedzone `*`; listę można przenosić do następnego wiersza. Reguły ZAM-41 [G 152–154]:

| Reguła | Odsyłacz |
|---|---|
| Zapis w kolejności listy, każda pozycja bezpośrednio po końcu poprzedniej, od adresu `a`. | [G 153] |
| Zmienna całkowita: 1 miejsce; ułamkowa: 2 miejsca; blok: tyle miejsc, ile zajmuje w pamięci operacyjnej. | [G 153] |
| Nazwa bloku bez `*` jest traktowana jak zmienna prosta. | [G 153] |
| Adres dla następnego zdania programista liczy sam. | [G 153] |
| „Dla każdej pozycji na liście, zapis odbywa się oddzielnie” (każda pozycja osobny dostęp do bębna; stąd zalecenie zapisu całych pól, nie pojedynczych zmiennych — długi czas oczekiwania). | [G 153] |
| Zmienna bez wartości: zapisuje się wartość „przypadkową nieokreśloną ... bez sygnalizacji błędów”. | [G 153–154] |
| Błędne: adres ułamkowy (`J/2`), adres ujemny (`- 127`). | [G 154] |

Ograniczenie typu argumentu `a` w innych źródłach: „liczba naturalna lub zmienna prosta całkowita dodatnia” [JL 102; W2 153]. G jest ogólniejsze (dowolne wyrażenie całkowite). [jedno źródło] dla szerszej wersji — brak sprzeczności w przykładach (G używa `J◊2`).

Typy: bęben nie zapamiętuje typów; przechowuje bity słów. Przy odczycie typ determinuje lista docelowa (§ 1.4).

### 1.4. `CZYTAJ Z BEBNA`

```
CZYTAJ Z BEBNA OD a : b1, b2,...,bn
```

(druk G 155 ma literówkę „CZATAJ Z BEBNA”). Zdanie przenosi kolejne miejsca bębna, od `a`, do pamięci operacyjnej zarezerwowanej dla zmiennych i bloków z listy, w kolejności listy; „ilość przenoszonych miejsc pamięci bębnowej zależy od typów i rozmiarów bloków ... lub typów zmiennych prostych” [G 155]. Błędy: „takie same ... jak przy zdaniach PISZ NA BEBEN oraz może być przeczytana przypadkowa zawartość pamięci bębnowej” [G 156]. Kolejność i typy na liście muszą się zgadzać z zapisem [W2 154: „kolejność wypisania zmiennych ... musi być zgodna z kolejnością zapisu liczb na bębnie”].

Zapis i odczyt dopuszczają różne podziały: blok można zapisać oddzielnie, a odczytać przez nadrzędną `STRUKTURA` (jedno zdanie, jeden dostęp) [G 154, 156] — patrz przypadki testowe T2–T3.

### 1.5. Błędy i wartości nieokreślone (ZAM-41)

- Źródła nie opisują żadnej **kontroli zakresu adresów bębnowych** ani sygnalizacji przekroczenia pojemności przez `PISZ NA BEBEN`/`CZYTAJ Z BEBNA`. Dodatek H nie zawiera żadnego kodu błędu dla bębna (przeszukany cały) [G 386–390]. [wniosek]: zachowanie poza pojemnością niezdefiniowane.
- Nie ma też sygnalizacji „niezapisane słowo”: odczyt z bębna miejsca nigdy nie zapisanego da „przypadkową zawartość” [G 156].
- Błąd 224 (translator, nie wykonanie): „Wymagania na pamięć bębnową, postawione przy pomocy zdania WYMAGANY BEBEN, nie mogą być spełnione”; 210: wolny bęben mniejszy niż `WYMAGANY BEBEN` [G 383–384; G 255].

### 1.6. ZAM-2 i różnice

| Cecha | ZAM-41 | ZAM-2 |
|---|---|---|
| Jednostka bębna | słowo krótkie 24 b | **słowo długie** (36 b), każda informacja 1 miejsce niezależnie od typu [G 327 (j)] |
| Zmienna całkowita | 1 miejsce | 1 miejsce |
| Zmienna ułamkowa | 2 miejsca | 1 miejsce |
| Typ `a` | wyrażenie całk. [G 152] | liczba naturalna lub zmienna prosta całk. dodatnia [W2 153–154] |
| Gwiazdka przy bloku | wymagana (inaczej zmienna prosta) | tak samo [W2 154, uwaga 3] |
| Przenoszenie listy | „Listę nazw można przenosić” | symbol `-` na końcu wiersza (`CZYTAJ Z BĘBNA OD 2134: X, A, -` / `R, B, * DZETA, KSI`) [W2 152] |
| Adresy w dyrektywach systemu | — | „podwojony adres bębnowy” [W2 213–218] |

Przeliczanie starego adresu na nowy [G 327, dodatek C (j)]: „dotychczasowa metoda liczenia adresów bębnowych jest poprawna tylko w przypadku przesyłania na bęben zmiennych prostych lub bloków typu całkowitego”; przy samych ułamkowych „wystarczy podwoić adres bębnowy (I)”: `CZYTAJ Z BEBNA OD I+I :` lub `PISZ NA BEBEN OD 2◊I :`. „Sprawa jest nieco bardziej skomplikowana w przypadku przesyłania bloków o różnych typach” (mieszanki nie rozstrzyga źródło). Dyrektywy W2 (`P` — adres bębnowy podwojony w dyrektywie, wypisywanie z bębna liczb ułamkowych/całkowitych/rozkazów) dotyczą systemu, nie języka [W2 209, 213–218] [jedno źródło].

Pochodzenie w ZAM-2: w W2 podano, że zdanie jest „odwrotne” do `CZYTAJ Z BĘBNA` i ma „analogiczne” uwagi [W2 153–154]. C1 opisuje to samo w druku 83–84 [C1 — wg `_notatki_niepelne/cz1_b.md`, niepełne].

Rozdziały w ZAM-2: wszystkie przełożone rozdziały „zapisane są w pamięci bębnowej”, a przejście `IDZ DO ROZDZIALU` przepisuje rozdział na miejsce poprzedniego [W2 95–124 (wiersz „Wszystkie rozdziały...”), W2 124–155 `IDZ DO ROZDZIALU`] — szczegóły w [08](08-podprogramy-i-rozdzialy.md). To są **rozkazy systemowe**, nie programisty; W2 nie ma rozkazów SAKO przesyłania na bęben poza dwoma opisanymi.

### 1.7. Bęben a rozdziały

Bęben (i taśma) jest sposobem przekazywania danych między rozdziałami, bo zmienne rozdziału nie przechodzą do następnego [G 216 → 08, § 6]. Przykład JL 13: rozdział 0 kończy `pisz na beben od 0:*zb` + `idz do rozdzialu:2`, rozdział 2 zaczyna się `czytaj z bebna od 0:*zb` [JL 155–156]. Przykład W2 7 (całkowanie): rozdz. 2 `PISZ NA BEBEN OD I: R` w pętli, rozdz. 3 `CZYTAJ Z BEBNA OD I: R` [W2 83–84].

---

## 2. Taśmy magnetyczne (ZAM-41)

### 2.1. Fizyka i standard zapisu

Zapis wg „standardu IMM” [G 157]. Cechy sprzętowe jednostki PT-2 [KO 32]: taśma 1/2 cala, 9 ścieżek (8 informacyjnych + kontrolna), do 5–7 jednostek na maszynę; bloki zmiennej długości (min. 3 słowa), słowo zapisywane w 3 kolejnych rzędach; pełna szpula rzędu 10 mln znaków. Te dane nie wpływają na semantykę SAKO.

**Blok TM** (jednostka zapisu): „masyw słów 24-bitowych” numerowany od zera; „maksymalny blok TM zawiera 1024 słowa danych”; dodatkowo suma kontrolna i numer bloku, tworzone i pomijane automatycznie [G 157].

Wg KO standard (dla całego ZAM-41; SAKO używa go przez podprogramy TM) [KO 117–122]:

- blok zawiera od 5 do 2048 słów; nagłówek: słowo 0 (bit 0 = R: 0 blok informacyjny, 1 organizacyjny; reszta numer bloku), słowo 1 (liczba słów informacji), słowo 2 (suma arytmetyczna słów 0 i 1), słowa 3–4 (suma kontrolna części informacyjnej), od słowa 5 dane lub metryka [KO 118];
- bloki organizacyjne: MEP (początek pliku), MEK (koniec pliku), MKZ (koniec zapisu), MKS (koniec szpuli), RER (rerun) [KO 118–119];
- MEP: słowa 5–17: tekst „MEP” w KW-8, nr sekcji pliku, nazwa pliku (18 znaków KW-8), data zapisania, data ważności, nr generacji, W (czy mogą być dalsze pliki), maks. długość dokumentu i bloku [KO 120–121]; MEK: „MEK”, data ważności, suma kontrolna pliku (suma sum kontrolnych bloków) [KO 121]; MKZ: „MKZ”, data ważności, W [KO 121]; MKS: „MKS”, suma kontrolna części pliku [KO 122].

**[sprzeczność niewielka]** SAKO a KO: G mówi o „czterech pierwszych znakach nazwy” zbioru jako znaczących [G 159], a KO o nazwie pliku z 18 znaków [KO 120]. Wniosek: translator SAKO podaje do metryki co najmniej cztery znaki, reszta nieistotna lub dopełniona [wniosek]. G (1024 słowa danych) a KO (2048 słów w bloku): wygląda na ograniczenie SAKO (podprogram TM tnie na 1024) [wniosek]. Dokładny algorytm sumy kontrolnej (PJEG): `DOM A+5` w pętli po słowach bloku, wynik w słowach 3–4 [KO 119]; interpreter nie musi go odwzorowywać (§ 5).

JL nie opisuje zdań taśmowych (przeszukano) [JL 1–196]; opisuje tylko bęben.

### 2.2. Zbiory, szpule, sekcje

| Pojęcie | Definicja | Odsyłacz |
|---|---|---|
| **Zbiór** | ciąg bloków: MEP, jeden lub więcej bloków danych, MEK; między zbiorami „nie może wystąpić na taśmie żaden zapis” | [G 157] |
| **MKZ** | metryka końca zapisu: na końcu wszystkich zbiorów na taśmie (nawet jednego) | [G 157] |
| **Szpula wielozbiorowa** | taśma z wieloma zbiorami (rys. 7): MEP, dane, …, MEK, MEP, …, MEK, MKZ; bloki numerowane od 0 (MEP = 0, dane 1, 2, MEK 3, MEP 4…) | [G 157–158] |
| **Zbiór wieloszpulowy** | zbiór na kilku szpulach (rys. 8): na końcu każdej szpuli oprócz ostatniej **MKS**, na początku następnej MEP; ostatnia kończy MEK, MKZ | [G 158] |
| **Sekcja** | część zbioru na jednej szpuli; numerowana od 1; zbiór w całości na jednej szpuli ma sekcję 1 | [G 158] |
| **Przejście ze szpuli na szpulę** | brak automatycznego; „stworzono jednak możliwość organizowania takiego przejścia we własnym zakresie” (`ZMIEN`, `ZNAJDZ` z numerem sekcji) | [G 158] |

MEP zawiera m.in. nazwę zbioru (znaczą pierwsze 4 znaki), numer sekcji, okres ważności w dniach od daty utworzenia; MEK m.in. sumę kontrolną wszystkich bloków danych; metryki są „tworzone przez zdania języka i przez nie rozpoznawane” [G 158–159].

### 2.3. Stacje

Do 8 stacji naraz, numery 0–7: 0 = TMA, 1 = TMB, 2 = TMC, …, 7 = TMH [G 159]. W programie `a` w każdym zdaniu to wyrażenie całkowite; nazwy stacji nie są słowami zastrzeżonymi, tylko zwykłymi zmiennymi, które trzeba zadeklarować `CALKOWITE` i ustawić (`TMA = 0`) [G 162, 164, 166 przykłady]; używa się też literałów (`OTWORZ 1, * : DAL, 1, 10`, `POSUN 0 : I`) [G 162, 169]. Nazwy TMA… w czołówce (`ZAPISZ : TMC, 124A, POC`, `TMB`) są osobnym mechanizmem [G 258–260] → `10-system-translator.md`. **Uwaga: zdania czołówki `ZAPISZ` i `POBIERZ` (zapis/pobranie programu wynikowego na taśmie) nie mają nic wspólnego ze zdaniami `ZAPISZ`/`POBIERZ` programu** [G 258–260, 391] — rozróżnia je miejsce (czołówka kończy się `TRANSLACJA`/`ZAPISZ`/`KONIEC`).

Niespecyfikowane: jak numer 0–7 jest wiązany z fizyczną jednostką (kanał–moduł `c - dd`) — wynika z konfiguracji zestawu; komunikaty `ZMIEN SZPULE NA c - dd` i `ODBLOKUJ c - dd` pokazują tę parę [G 172–173]. Błąd 228: „Zestaw maszyny użytkowej nie posiada taśmy magnetycznej o nazwie wskazanej przez ZAPISZ lub POBIERZ” [G 384] dotyczy zdań czołówki; błąd wykonania `XT` (poniżej) — numeru stacji w zdaniu programu.

### 2.4. Funkcje `CHR` i `BTM`

| Funkcja | Argument | Wartość | Odsyłacz |
|---|---|---|---|
| `CHR(n)` | całkowity 0–7 (numer stacji) | liczba całkowita opisująca sytuację po ostatnio wykonanym zdaniu taśmowym tej stacji; znaczenie zależy od zdania | [G 307, 159] |
| `BTM(n)` | całkowity 0–7 | numer bloku TM, który znajduje się „bezpośrednio przed urządzeniem odczytującym (zapisującym)”; jest to blok, który odczyta `POBIERZ` | [G 307, 159] |

Obie są funkcjami całkowitymi i podstawia się je jak `MAX` [G 307]. Spis w Dodatku B: `CHR (X)` — „scharakteryzuj taśmę magnetyczną”, `BTM (X)` — „nr bloku taśmy magnetycznej” [G 307].

Użycie: `GDY CHR (0) = 0 : NASTEPNY, INACZEJ 1 BLEDY` [G 167].

### 2.5. Zdania

Wszystkie opisane wg [G 160–173]; jeżeli nie podano inaczej, „stacja `a`” = wyrażenie całkowite 0–7.

#### `OTWORZ a [, {* | x}] : y [, s [, w]]` [G 160–162]

Zapisuje MEP (początku zbioru lub sekcji). Taśma musi być założona na stacji `a`. `y` — nazwa nowego zbioru (4 znaki znaczące), `s` — numer sekcji, `w` — okres ważności w dniach.

| Drugi parametr | Skutek |
|---|---|
| brak: `OTWORZ a : y…` | MEP od początku taśmy; „zakłada się, że na taśmie nie ma istotnych danych, a jeżeli były, to wszystkie ulegną zniszczeniu” |
| nazwa `x`: `OTWORZ a, x : y…` | znajduje na taśmie zbiór `x` i „zamiast jego metryki wpisuje metrykę nową” `y`; zniszczone dane `x` i zbiorów po nim; zakłada się istnienie MEP `x` |
| `*`: `OTWORZ a, * : y…` | MEP po ostatnim zbiorze; poprawność zależy od tego, czy taśma ma poprawny MKZ |

Domyślnie: bez `w` okres 0 dni; bez `s` i `w` jednocześnie (nie wolno pominąć samego `s`): sekcja 1, ważność 0. Po zapisie MEP stacja gotowa do zapisu pierwszego bloku danych. `CHR`: 0 — poprawnie; 1 — brak zbioru, w miejsce którego chcemy zapisać; 2 — błędy zapisu; 3 — błąd odczytu w trakcie poszukiwania. Przykłady błędne: `OTWORZ TMB, * : DAL1` (poprzedni zbiór `DAL` nie został zamknięty, brak MKZ), `OTWORZ TMA,ALA : NOWY` (nie ma zbioru `ALA`) [G 162].

#### `ZAPISZ a [, z] : b1, b2,...,bn` [G 163–165]

Tylko **nazwy bloków** (bez `*`!), `z` — zmienna całkowita, dostaje numer pierwszego zapisanego bloku TM. Blok o ≤ 1024 słowach krótkich = jeden blok TM; większy dzielony na bloki po 1024, ostatni krótszy. Po zdaniu stacja gotowa do zapisu następnego bloku TM. Koniec taśmy: taśma wraca do położenia sprzed zdania; można jeszcze zapisać MKS; `CHR` = 0 zapis poprawny, = 1 sygnał końca taśmy. Błędne: `ZAPISZ TMA, I : * A` (gwiazdka; nie otwarto zbioru), `ZAPISZ TMA : B`, gdy `B` jest zmienną prostą [G 165].

#### `ZAMKNIJ (S) a` / `ZAMKNIJ (Z) a` [G 166]

`S`: MKS (koniec szpuli). `Z`: MEK + MKZ; potem taśma cofnięta o jeden blok TM (głowica przed MKZ), więc można dopisać następny zbiór bez ponownego szukania końca. `CHR`: 0 — zapis poprawny, 1 — nie udało się zapisać metryk. Litery `S`, `Z` w nawiasie to stałe typu zdania, nie zmienne [G 330].

#### `ZNAJDZ a : y [, s]` [G 167–168]

Odszukuje zbiór `y` na taśmie stacji `a` i sprawdza numer sekcji (domyślnie 1). Po znalezieniu gotowość do czytania pierwszego bloku TM zbioru (pierwszy blok danych, nie MEP? — patrz Pytania). `CHR`: 0 — znaleziono; 1 — brak zbioru; 2 — zbiór istnieje, ale inny numer sekcji; 3 — błąd odczytu.

#### `POSUN a : n` [G 169]

Ustawia głowicę przed blokiem TM nr `n` na taśmie stacji `a`; blok ten będzie czytany pierwszy przy `POBIERZ`. Nie zmienia `CHR`. **[sprzeczność w druku]** w ramce parametr `a` opisany „numer sekcji”, w tekście „numer stacji” [G 169]. Z przykładu `POSUN 0 : I` (po `ZAPISZ 0, I : A`) wynika, że to stacja [wniosek].

#### `POBIERZ a [, n] : b1, b2,...,bn` [G 170–171]

Czyta bloki TM do bloków z listy; od bloku `n`, a gdy go brak, od bieżącego (przed głowicą). Kolejne bloki TM idą kolejno do kolejnych bloków listy. „Pojemność każdego bloku musi być dokładnie taka jak suma długości bloków TM do niego wprowadzanych” (w szczególności długość jednego bloku TM). `CHR`: 0 — dobrze; 1 — metryka końca zbioru (zawartość bloków nieokreślona, głowica zatrzymana przed metryką); 2 — MKS; 3 — inny blok nie będący blokiem danych (np. MEP); 4 — błędy odczytu.

#### `ZMIEN a` [G 172–173]

Drukuje na monitorze `ZMIEN SZPULE NA c - dd` (`c` — kanał, 1 cyfra; `dd` — moduł, 2 cyfry) i zawiesza program do „odwieszenia” przez operatora (`LIKWIDUJ STOP`, czołówka). Konieczne, gdy na tej samej stacji w trakcie programu zmienia się taśma; nie jest potrzebne, gdy od początku jest założona właściwa. Po zdaniu `CHR` = 0.

#### Blokada zapisu, komunikat `ODBLOKUJ`

„Przy pierwszej próbie zapisu na danej stacji sprawdza się, czy zapis jest dozwolony”; jeśli zabroniony — komunikat `ODBLOKUJ c - dd` i zawieszenie do odwieszenia; potem ponowna próba [G 173]. Jest to zachowanie maszyny, nie osobne zdanie.

### 2.6. Stan taśmy po zdaniach (do symulacji)

Po `OTWORZ` — głowica za MEP; po `ZAPISZ` — za zapisanymi blokami; po `ZAMKNIJ (Z)` — przed MKZ; po `ZNAJDZ` (CHR 0) — przed pierwszym blokiem danych zbioru; po `POSUN a:n` — przed blokiem `n`; po `POBIERZ` — za przeczytanymi blokami (`BTM` = numer następnego) [wniosek z G 159, 163, 166, 167, 169, 170]. Numeracja: MEP bloku 0 jest numerem 0; pierwsze dane = 1 (w przykładzie po `OTWORZ TMA : WYNIKI` pierwszy `ZAPISZ` zapisuje blok TM nr 1) [G 164].

---

## 3. Błędy wykonania związane z taśmami [G 389–390]

Błąd wykonania drukuje dwie litery przez kilkadziesiąt znaków, a potem program liczy dalej albo się zatrzymuje, z podaną „przyczyną zakończenia” [G 386]. Dotyczące taśm:

| Kod | Treść | Skutek | Odsyłacz |
|---|---|---|---|
| `XT` | błędny numer taśmy magnetycznej w zdaniu współpracy z taśmami | koniec, przyczyna zakończenia 62 | [G 389] |
| `XZ`, `XP`, `XC` | sygnalizowane przy współpracy z taśmami; każdy związany z wartością `CHR` danego zdania (tabela niżej); nie ma tu osobnego opisu skutku (w tym, czy program kontynuuje) | nie podano | [G 389–390] |
| `RB` | rozdział programu pobierany do wykonania z taśmy nie dał się odczytać | koniec, przyczyna 3 | [G 389] |

Tabela [G 390]:

| Zdanie | `CHR` | Wypisywany błąd |
|---|---|---|
| `OTWORZ` | 1 | `XZ` |
| `OTWORZ` | 2 | `XP` |
| `OTWORZ` | 3 | `XC` |
| `ZAMKNIJ` | 1 | `XP` |
| `ZNAJDZ` | 1 | `XZ` |
| `ZNAJDZ` | 3 | `XC` |
| `POBIERZ` | 4 | `XC` |

Wnioski [wniosek]: litery sugerują `C` = czytanie, `P` = pisanie, `Z` = zbiór (brak zbioru); zdania `ZAPISZ` (CHR 1 = koniec taśmy), `ZNAJDZ` CHR 2 (zła sekcja), `POBIERZ` CHR 1–3 (metryki) **nie** wypisują błędu, program ma sam zbadać `CHR`. Zdanie G 166 mówi dodatkowo, że `OTWORZ`, `ZAMKNIJ` itd. „może nastąpić sygnalizacja błędów na urządzeniu wyjściowym (patrz ... Spis błędów etapu wykonania; DODATKI B i H)” [G 162].

Błędy translatora o taśmach (czołówka, nie język): 6, 17–19, 91, 207–220, 226–231 [G 378–385] — `10-system-translator.md`.

---

## Przypadki testowe

Wszystkie z książek; wynik z opisu autorów.

**T1. Adresy `PISZ NA BEBEN`** [G 153]:

```
1) BLOK (3) : A,B
2A) PISZ NA BEBEN OD 0 : C,*B, A
```
Wynik: `C` (ułamkowa) → miejsca 0–1; `B` (`BLOK(3)`, 4 elementy ułamkowe) → 2–9; `A` (zmienna prosta, ułamkowa) → 10–11; „pierwsze miejsce wolne ... dwunaste” (11 w numeracji od zera + 1: tekst G mówi „dwunaste”, czyli adres 12). Nazwa bloku `A` stoi na liście bez `*`, więc jest zmienną prostą (2 miejsca), a nie blokiem — tak podaje książka. Jeżeli `C` i `A`,`B` nie dostały wartości — zapis wartości przypadkowych bez błędu.

**T2. Pole i podpole** [G 154]:

```
CALKOWITE : I,J
BLOK (2) :A,I
PISZ NA BEBEN OD 1000 : *A,*I
```
`A` zajmie 6 miejsc, `I` 3, wolne miejsce od adresu 1009. Następnie `STRUKTURA (6+3-1) : I` i `PISZ NA BEBEN OD 1000 : *I` robią to samo. `J = 1009`, `PISZ NA BEBEN OD J◊2 : *A` zapisuje `A` od adresu 2018 (`◊` = mnożenie).

**T3. Odczyt przez strukturę** [G 156]: `BLOK (3) : A,B,D,E`; `STRUKTURA (2◊4 -1): E` (`E` obejmuje E i D, 8 elementów); `CZYTAJ Z BEBNA OD O : *E` — „za jednym dostępem ... pobraliśmy wartości do bloków E i D”. `CZYTAJ Z BEBNA OD 1000: *B` pobiera 8 pierwszych słów zapisanych przykładem T2 [G 156].

**T4. JL: adres elementu** [JL 102–103]: blok całkowity `A` zapisany `PISZ NA BEBEN OD 100 : *A`; ostatni tysiąc (elementów 4000–4999) czyta `CZYTAJ Z BĘBNA OD 4100 : *B`; ułamkowy — od `8100`; pojedynczy `A(726)`: całkowity `OD 826`, ułamkowy `OD 1553`. **Uwaga**: dla ułamkowego wynik 100 + 2·726 = 1552, nie 1553 [JL 103]; to sprzeczność druku albo przyjęcie numeracji elementów od 1 [niepewne].

**T5. JL: blok 5000 elementów porcjami po 100** [JL 103]:

```
BLOK (99) : A
*11) CZYTAJ : * A
     PISZ NA BEBEN OD K : * A
 12) POWTORZ OD 11 : K = 100 (100) 5000
```
(`K` startuje od 100; przepis kolejnymi paczkami.)

**T6. ZAM-2 / W2** [W2 63]: `PISZ NA BEBEN OD 0:R`, potem w pętli `PISZ NA BEBEN OD M:N,*W` z `M=M+N+1`; w ZAM-2 każde miejsce bębna jest słowem długim. Przykład 7 [W2 83–84]: wynik integralny `PISZ NA BEBEN OD I: R` z `I=I+1`, a następnie w kolejnym rozdziale `CZYTAJ Z BEBNA OD I: R`.

**T7. Cykl taśmowy** [G 164, 170–171]:

```
CALKOWITE : I
BLOK (100) : A,B
BLOK (200+1) :C,D
OTWORZ 0 : ROBO
ZAPISZ 0,I : B,A,D
ZAMKNIJ (Z) 0
ZNAJDZ 0 : ROBO
GDY CHR (0) = 0 : 1, INACZEJ NASTEPNY
1) POBIERZ 0 : D,C
POSUN 0 : 2
POBIERZ 0 : D
```
Rozmiary: `BLOK (100)` = 101 elementów ułamkowych = 202 słowa; `BLOK (200+1)` = 202 elementy = 404 słowa. Zapis tworzy bloki TM: nr 1 = `B` (202 słowa), nr 2 = `A` (202), nr 3 = `D` (404). Pierwsze `POBIERZ 0 : D,C` jest poprawne (TM 1 i 2 do `D`, TM 3 do `C`). Po `POSUN 0 : 2` zdanie `POBIERZ 0 : D` jest **błędne**: blok TM nr 2 ma 202 słowa, nr 3 — 404, a `D` ma 404 [G 171]. Książka nie podaje skutku, tylko „błąd”.

**T8. `ZAPISZ` dzieli blok** [G 164–165]: `BLOK (400-1,3) : A` (1600 elementów ułamkowych = 3200 słów), `BLOK (199) : J,B` (`J` całkowite = 200 słów, `B` = 400 słów). `ZAPISZ TMA : B,J` daje blok TM 1 = 400 słów (`B`), TM 2 = 200 słów (`J`). `ZAPISZ TMA, I : A` daje `I = 3`, bloki TM 3–6: 1024, 1024, 1024, 128 słów. Dalej `STRUKTURA (200+100-1) : B`, `ZAPISZ TMA, BLOK 1 : B` daje `BLOK 1 = 7`: całe pole `B` z podpolem `J` w jednym bloku TM nr 7.

**T9. OTWORZ i błędy** [G 162]: `TMA = 0`, `TMB = 1`, `TMD = 3`; `OTWORZ TMA: WYNIKI` (zbiór `WYNI`); `OTWORZ 1, * : DAL, 1, 10`; `OTWORZ TMD, STARY : NOWY`. Następnie `OTWORZ TMB, * : DAL1` kończy się błędem (brak MKZ po `DAL`), `OTWORZ TMA,ALA : NOWY` — `CHR = 1` → komunikat `XZ`.

**T10. `ZNAJDZ` z obsługą** [G 167–168]:

```
ZNAJDZ 0 : DANE
GDY  CHR (0) = 0 : NASTEPNY, INACZEJ 1 BLEDY
1 BLE) GDY CHR (0) = 1 : 1BRAK, INACZEJ 2 BLEDY
1 BRAK) TEKST WIERSZY 1
        BRAK ZBIORU NA TASMIE
        ZNAJDZ 0 : DANE, 2
2 BLE) TEKST WIERSZY 1
        ZAŁOŻONO NIE TE SEKCJE LUB BLEDY ODCZYTU
        STOP NASTEPNY
        KONIEC
```

**T11. `ZMIEN`** [G 173]: `ZMIEN 0` i `ZMIEN TMA` (po `TMA = 0`) wypisują `ZMIEN SZPULE NA c - dd` i zawieszają program; `CHR (0)` po nim = 0.

**T12. `ZAMKNIJ`** [G 166]: `ZAMKNIJ (S) 1`, `ZAMKNIJ (Z) 2`, `ZAMKNIJ (Z) TMA`.

---

## Wskazówki dla implementacji

Podział: co jest mierzalne programem SAKO i musi być dokładne, a co pozostaje po stronie maszyny.

**Bęben**
1. [pewne] Bęben = tablica słów krótkich 24-bitowych indeksowana od 0. Interpreter z liczbami o innej reprezentacji ma wyliczać zajętość tak jak książka: całkowita = 1, ułamkowa = 2, blok = jego rozmiar w słowach krótkich (patrz [06](06-deklaracje-i-pamiec.md)). To samo musi być w `CZYTAJ Z BEBNA`. Najprostszy model [wniosek]: wektor słów, przy zapisie rozbijaj wartość na słowa krótkie (ułamkowa = 2 słowa), przy odczycie składaj; wtedy zachowują się też przypadki mieszane (zapis jako blok, odczyt jako zmienne), oraz T2–T3.
2. [wniosek] Adres `a` poza pojemnością: źródła milczą — zalecany błąd wykonania własny (diagnostyczny), z adnotacją, że oryginał nie sygnalizował. Wartość niezainicjowana: „przypadkowa” — można zwracać 0 lub tę samą, nigdy nie zakładając sprawdzania.
3. [wniosek] Pojemność: parametr (domyślnie ok. 40 000 słów, wg `BEB = 42384` w JL). Obszar programu wynikowego na bębnie dla interpretera można pominąć (kod nie leży na bębnie), ale wtedy programy, które celowo piszą wysoko, pisałyby na „puste” bębnie — to jest bezpieczne uproszczenie. Dla ZAM-2: słowo długie, każda informacja jedno miejsce (ułamkowa też), adres bez podwajania; to ma być **osobny tryb**.
4. Trwałość: bęben przeżywa przejścia między rozdziałami (to jest sens funkcji § 1.7) [pewne]; w ramach jednego uruchomienia trzymać w pamięci. Plik na dysku tylko, gdy chcemy zachować między uruchomieniami (nie wynika ze źródeł).
4a. [realizacja] `sako -b R:M[:PLIK]` liczy obszar danych jako pojemność fizyczna `M` − 23 152 (system, wersja SO [G 152]) − program wynikowy z kompilatora (obrazy rozdziałów + dane początkowe tablic), czyli układ [G 240–242] z programem na końcu pojemności. `BEBEN : k` [G 242] nie jest obsługiwane. Zob. docs/interpreter.md §4.5.

**Taśmy**
5. [wniosek] Najwygodniej modelować każdą stację 0–7 jako plik lub strumień **logicznych bloków TM**: lista rekordów typu `MEP{nazwa[4 znaki], sekcja, ważność}`, `DANE{słowa[≤1024]}`, `MEK`, `MKS`, `MKZ`, plus pozycja głowicy (numer bloku). Wystarczy to do wszystkich 7 zdań i `CHR`/`BTM`; sumy kontrolne i bity techniczne można pominąć (są „automatyczne” [G 157]).
6. Stan wykonania do odwzorowania: pozycja głowicy (§ 2.6), `CHR` per stacja (ostatniego zdania), numer bloku `BTM`, tryb (czytanie/pisanie) — błąd 230 translatora sugeruje taśmę „otwartą do czytania” [G 384] (dotyczy czołówki; w SAKO nie ma osobnego otwarcia do czytania).
7. `ZAPISZ`: dzielenie bloku > 1024 słów na kawałki po 1024 + reszta; zwrot `z` = numer pierwszego zapisanego bloku. Test `POBIERZ` wymaga sprawdzenia sumy długości; niezgodność → [wniosek] błąd, książka nazywa przykład „błędnym” [G 171], ale nie podaje skutku (T7).
8. `ZNAJDZ`: przeszukanie od początku taśmy po MEP o nazwie równej w 4 pierwszych znakach; porównanie sekcji; dla `OTWORZ a, x` taki sam algorytm (`CHR` 1 = brak).
9. `ZMIEN`: w interpreterze realizacja = komunikat + (opcjonalnie) wyczyszczenie stanu stacji i otwarcie innego pliku. `LIKWIDUJ STOP` (czołówka) — w interpreterze zwykle pomijać odwieszenie.
10. Format plików taśmy (jeśli zewnętrzne): dowolny; **jeśli** ma być zgodność z taśmami ZAM-41, to wg KO 117–122 (bloki 5–2048 słów, nagłówek 5 słów, metryki w KW-8).

**Rzeczy bardzo niedookreślone** — patrz Pytania 1, 3, 5, 6.

---

## Pytania otwarte

1. **Co dokładnie odczytuje pierwsze `POBIERZ` po `ZNAJDZ`/`OTWORZ`?** G: „gotowe do odczytu pierwszego bloku TM znalezionego zbioru” [G 167]; w T7 `POBIERZ` po `ZNAJDZ` czyta pierwszy blok *danych* (nr 1) — czy MEP jest pomijany przez `ZNAJDZ`, czy przez `POBIERZ`? Przykład T7 sugeruje, że głowica stoi po MEP [wniosek].
2. Deklaracja `BLOK (4) : BLOK` w przykładzie `ZAPISZ` [G 164]: nazwa `BLOK` pokrywa się ze słowem kluczowym — druk, nie wiadomo, czy zamierzone.
3. Przykład T1: `A` zadeklarowane jako blok, a na liście bez `*` — wg zasady zmienna prosta (celowo?) [G 153].
4. `POSUN`: stacja czy sekcja (ramka vs tekst) [G 169].
5. Kontrola zakresu adresów bębnowych: brak w Dodatku H; czy system sprzętowo zgłasza błąd (blokada zapisu klucza ścieżek [KO 32]) — nieopisane w SAKO.
6. Skutki błędów `XC`, `XP`, `XZ`: czy program kontynuuje po sygnalizacji? G tylko mapuje je na `CHR` [G 389–390]. Dla `XT` — przyczyna 62.
7. Mieszane typy przy przeliczaniu adresów ZAM-2 → ZAM-41: „nieco bardziej skomplikowana” — bez reguły [G 327].
8. JL T4: 1553 czy 1552 (ułamkowy, A(726)) [JL 103].
9. Maks. rozmiar bloku TM: G 1024 słowa danych [G 157] vs KO 2048 słów w bloku [KO 118]. Różnica prawdopodobnie wynika z ograniczenia podprogramu SAKO.
10. Nazwa zbioru: 4 znaki znaczące [G 159] vs 18 znaków w MEP [KO 120] — czy `OTWORZ` zapisuje dłuższą nazwę.
11. Wiązanie numerów stacji 0–7 z urządzeniami i wymóg czołówki dla taśm używanych w programie (nazwy `TMA`… w czołówce [G 159]) — nie wiadomo, czy wymagane przy `OTWORZ`.
12. Co dzieje się z `CHR` po `ZAPISZ` po sygnale końca taśmy i późniejszym `ZAMKNIJ (S)` — typowy cykl wieloszpulowy nie ma w G żadnego pełnego przykładu (nie ma `OTWORZ ..., s` po `ZMIEN`).
13. Czy `MKS` czytane przez `POBIERZ` (CHR 2) powoduje przesunięcie głowicy za metrykę; nie opisano [G 170–171].
14. ZAM-2: C1 i W2 nie mówią nic o taśmach magnetycznych; dla nich pamięć „pośrednia” to wyłącznie bęben i taśma dziurkowana [W2 152–154].
