# System operacyjny, translator, czołówka i diagnostyka

Rozdział opisuje, jak program SAKO trafia do maszyny, jest tłumaczony i uruchamiany, oraz jak system i translator komunikują błędy. Głównym źródłem jest **G** (ZAM-41, Część II „Korzystanie z translatora”, PDF 222–291, oraz Dodatki G–L, PDF 377–398). Uzupełniają go **JL** (praktyczny podręcznik do ZAM-41: czołówki, obsługa operatorska, wydruki przykładów), **KO** (kompendium SO-141, tylko tło) i dla ZAM-2 **W2** rozdz. 8 (PDF 200–221). Mińsk-22 pominięto.

Odsyłacze: numery to strony **PDF** źródła. Zdania i cechy języka opisane już gdzie indziej są tylko wskazane: liczby i `NIWELUJ NADMIARY` w [03](03-liczby-i-arytmetyka.md) §7.2, `STOP`/`GDY KLUCZ`/`SKOCZ WEDLUG` w [05](05-zdania.md), `DRUKUJ`/`DOL`/`SEL`/`CZYTAJ` w [07](07-wejscie-wyjscie.md), `ROZDZIAL`/`IDZ DO ROZDZIALU`/`PODPROGRAM` w [08](08-podprogramy-i-rozdzialy.md), strukturę programu w [11](11-gramatyka.md).

## 1. Przebieg pracy

### 1.1. Zadanie w SO-141 (ZAM-41)

Każdy problem rozwiązywany na ZAM-41 pod SO-141 składa się z czterech części [G 224]:

1. czołówki systemu (język JOM, §1.2),
2. czołówki translatora (§2),
3. programu w SAKO,
4. ewentualnych danych programu wynikowego.

Czołówka translatora „powinna zawsze występować przed programem napisanym w języku SAKO i musi zawierać przynajmniej jedno zdanie, oznaczające między innymi koniec czołówki” [G 223] [pewne]. Jeśli czołówka nie kończy się zdaniem `TRANSLACJA` (lub `ZAPISZ`), po niej nie ma programu źródłowego [G 223, 235].

Typowy przebieg (prosty problem `PROBLEM : SAKO, PROGRAM`) [G 228, 236]:

| Krok | Co robi system | Wynik |
|---|---|---|
| 1 | JOM czyta czołówkę systemu (domyślnie z CTP1, kod M2) i drukuje nagłówek `TYTUL` | konfiguracja zestawu na wyjściu 0 translatorów [G 227] |
| 2 | wywołanie translatora SAKO: czyta czołówkę translatora, potem program źródłowy, rozdział po rozdziale | program wynikowy na bębnie (rozdziały, opcjonalnie słowniki, sekcja startowa) [G 236, 240] |
| 3 | `PROGRAM`: system przekazuje sterowanie programowi wynikowemu, który czyta dane z wejść programów | wyniki na wyjściach programów |
| 4 | opcjonalnie `ZAKO`: wypisuje przyczynę zakończenia i post mortem | §3.4 |

Szczegóły kroków:

- Translator tłumaczy **każdy rozdział oddzielnie**, a następny dopiero po całkowitym przetłumaczeniu poprzedniego [G 240] [pewne].
- Jeżeli translacja wykryła błąd z grupy 2 lub 3 (§3.1), wywołanie `PROGRAM` w czołówce systemu „zostanie pominięte” (chyba że `IGNORUJ BLEDY` pozwala na grupę 2) [G 248] [pewne]. `ZAKO` wywołany po takim pominięciu wypisze `PRZYCZYNA ZAKONCZENIA TRANSLATORA SAKO` [G 286].
- Program wynikowy może być wykonany wielokrotnie (`PROBLEM : SAKO, PROGRAM, PROGRAM, ZAKO`); `ZAKO` opisuje wtedy ostatnie wykonanie [G 228].
- Program można zapisać na taśmie magnetycznej (`ZAPISZ`) i później pobrać (`POBIERZ`) bez ponownej translacji [G 258–264]. Wykonanie programu pobranego czyta rozdziały z bębna albo wprost z taśmy [G 262].
- Konfiguracja minimalna: ok. 7 tys. słów PAO (razem z SO-141 min. 12K), bęben ≥ 8K słów, jedno wejście i jedno wyjście; pełna: dużo większy bęben i dwie dodatkowe stacje TM (biblioteka źródłowa i biblioteka programów wynikowych) [G 224–225].

### 1.2. Czołówka systemu (JOM)

Pełny opis JOM jest poza SAKO („ZAM-41, Oprogramowanie, część I”); G omawia sześć zdań [G 226] [pewne]:

| Zdanie | Funkcja |
|---|---|
| `WEJŚCIA PROGRAMOW`, `WEJŚCIA TRANSLATOROW` | symboliczne wejścia programu wynikowego / translatorów |
| `WYJŚCIA PROGRAMOW`, `WYJŚCIA TRANSLATOROW` | symboliczne wyjścia programu / translatorów |
| `WEJŚCIA`, `WYJŚCIA` | skrót: para zdań o identycznych parametrach (programów i translatorów) [G 230] |
| `TYTUL : tekst` | tekst do drukowania po nagłówku systemu (tekst do `;` lub `.`) [G 227] |
| `PROBLEM : n1, n2, …` | lista zadań w kolejności wykonania, **najwyżej 8** [G 228] |

Składnia JOM [G 226]: zwrot, dwukropek, parametry; zdania oddzielone średnikiem (LF nie kończy zdania); **kropka kończy czołówkę systemu** (może zastąpić średnik); wiersz zaczynający się od `:` do LF to komentarz.

**`PROBLEM`.** Nazwy translatorów i programów, rozdzielone przecinkami; `SAKO`, `ZAKO`, `POPR`; słowo `PROGRAM` oznacza „program ostatnio przygotowany przez translator”. Kolejność wykonania = kolejność na liście [G 228].

**Definicja wejścia/wyjścia** (n = 0–15) [G 229]:

```
n = npp (nuz, nd)        npp – podprogram obsługi, nuz – urządzenie, nd – dekoder
n = npp (nuz)            bez dekodowania znaków
```

Te same numery w zdaniach o różnych zwrotach oznaczają różne urządzenia symboliczne [G 229]. Nazwy [G 230–231]:

| Rodzaj | Nazwy |
|---|---|
| urządzenia | `DW` drukarka wierszowa; `CTP1`, `CTP2` czytniki taśmy papierowej; `PTP1`, `PTP2` perforatory; `TMA`, `TMB`, … `TMP` stacje taśm magnetycznych |
| podprogramy | `PCTP` czytanie taśmy papierowej; `PPTP` perforacja; `PDW` drukarka; `PCTM` czytanie TM zapisanej przez SMAD |
| dekodery | `DM2C` (M2 → KW6, czytanie); `DM2P` (KW6 → M2, pisanie); `DFE6` (FERRANTI → KW6); `KØFE` (KW6 → FERRANTI; w druku „KØFE”); `DDW1` zwykłe kody drukarek; `DDW2` rozszerzone kody drukarek |

Kody opisuje [02](02-leksyka-znaki-kody.md) i G Dodatek A [G 293–297].

**Wartości domyślne** [G 232] [pewne]: jeśli wejścia i wyjścia o numerze 0 nie zdefiniowano, jest to równoważne `0 = PCTP (CTP1, DM2C)` (wejścia) i `0 = PPTP (PTP1, DM2P)` (wyjścia); czołówka systemu ma być wyperforowana w M2 i podłożona do CTP1; zalecany ok. 30 cm czystej taśmy między czołówką systemu a translatora i między programem a danymi.

Przykłady czołówek systemu [G 231–233]:

```
1) TYTUL : PRZYKŁAD 1 ;  PROBLEM : SAKO, PROGRAM.
2) WYJŚCIA : 0 = PDW (DW, DDW1) ;  PROBLEM : SAKO, PROGRAM.
3) WYJŚCIA : 0 = PDW (DW,DDW1) ;  PROBLEM : SAKO, PROGRAM, ZAKO.
4) WYJŚCIA PROGRAMÓW : 1 = PDW (DW,DDW1) ;           (dwa wyjścia programu: 0 domyślne, 1)
   WYJŚCIA TRANSLATORÓW : 0 = PDW (DW,DDW1) ;  PROBLEM : SAKO, PROGRAM.
5) WEJŚCIA TRANSLATORÓW : 0 = PCTM (TMA), 1 = PCTM (TMB), 2 = PCTP (CTP1,DM2C) ;
   WYJŚCIA TRANSLATORÓW : 0 = PDW (DW,DDW1) ;  PROBLEM : POPR.
```

W przykładzie 4 program wynikowy przełącza wyjścia funkcjami języka: `Z = DOL 16+1,*B` (dołącz wyjście 1; numery wyjść = 16+n), `Z = SEL (16+1)`, `Z = SEL (16)` [G 233; funkcje w G Dodatku B, patrz [07](07-wejscie-wyjscie.md)].

**Uwaga o druku.** W korpusie JL zwroty bywają skrócone i pisane małymi literami: `p:sako,program,zako;` `wy:0=pdw(dx,ddx1);` `t:przyklad nr 2.` oraz `wyp`, `wyt`, `wep`, `wet` (wyjścia/wejścia programu/translatora) [JL 42–44, 110]. Nazwa drukarki w JL to `dx`, w G `DW` [sprzeczność kosmetyczna: ten sam egzemplarz systemu w różnych edycjach, §7]. JL podaje limit **6** zadań w problemie [JL 42] wobec 8 w G [G 228] [sprzeczność].

### 1.3. Nagłówek systemu (`TYTUL`) i wydruk startowy

Przed pierwszym zdaniem problemu system wypisuje na wyjście 0 translatorów informacje o konfiguracji: pojemność PAO, pojemność bębna, priorytet (liczba po `ZEST`) oraz tekst z `TYTUL` [G 227] [pewne]. Wzorzec z G:

```
ZAM-41 - SO 141 BCO (A) 224/404 - ZEST 0 (C)- 28.1.72 (28)/48
SUPERVISOR = SVC  PAO = 15872  BEB = 34192
```

(JL: `ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/60`, `BEB = 42384` [JL 111]). Priorytet (0 lub 1) jest potrzebny do formuł monitora (§2.4) [G 249].

### 1.4. System operacyjny SO-141 (krótko, KO)

SO-141 (dawniej SO-41) jest pisany w PJEG i wykonywany z taśmy systemu; biblioteka systemu zawiera translatory (m.in. SAKO, SAS, JOM, ZAKO, POPR), funkcje języków, programy manipulacyjne i testy; edycje oznaczone trzema literami (np. BCW, ponad 50 edycji) [KO 42–43]. Jednostką przetwarzania jest **problem** złożony z **kroków** (wykonanie programu z biblioteki systemu albo programu wytworzonego przez translator) [KO 56]. Wejścia i wyjścia są **symboliczne** (do 16 wejść i 16 wyjść, osobno dla translatorów i programów), z dekoderem zewnętrznego kodu na KW-6/KW-8 [KO 57–58]. Możliwa wieloprogramowość (reżimy A/B/C, zwykle co najwyżej dwa programy) [KO 43–44]. Co z tego ma sens dla interpretera SAKO: tylko symboliczne WE/WY i pojęcie problemu; resztę (zestawy, supervisor, SDY) pomijamy. Opis wywołań systemu i monitora: [KO 100–109, 147–153, 179–189], poza zakresem tego rozdziału.

Czynności operatorskie z JL (tło, nie wpływają na semantykę języka) [JL 51–56]: wczytanie przy wciśniętych kluczach 19, 20, 21 i „zgłoszeniu operatora”; klucze 19/20/21/22/23 = ciąg dalszy/czytnik/perforator/problem/program; wyrzucenie problemu (19 + 22 + ZO) i wyrzucenie programu z wydrukiem POST MORTEM (19 + 23 + ZO); monitor przyjmuje formuły `0 - Z *` (zawieszenie), `0 - S *` (odwieszenie), komunikat `NIE ROZUMIEM` przy złej strukturze polecenia [JL 54–56].

### 1.5. SMAD (POPR): przetwarzanie tekstów na taśmie, przegląd

SMAD (System Magazynowania i Aktualizacji Dokumentów; w `PROBLEM` jako `POPR`) zapisuje teksty, także źródła SAKO, na taśmie magnetycznej, i przetwarza je [G 279; KO 49]. Tu tylko przegląd (opis w [1] w literaturze G, PDF 399):

- Instrukcje czytane z wejścia symbolicznego 2 translatora; zwrot musi zaczynać się od `::` na początku wiersza (bez spacji), identyfikują dwie pierwsze litery, parametr po dwukropku; w tekście nie może wystąpić `LF::` [G 279].
- Tekst dzieli się na **strony** z dwuwierszowym nagłówkiem `::----------` i `: [W] - ns -`; `ns` ≤ 8 znaków (cyfry, litery, kropki; zero = litera O); strona ≤ 1000 wierszy; nagłówki są dla SAKO komentarzami [G 280–281].
- Wejścia translatorów: 0 = taśma główna (TMA), 1 = TMB (stara wersja przy aktualizacji), 2 = czytnik [G 279, 283]. Wyjście 0 = dokumentacja.

| Instrukcja (skrót) | Znaczenie |
|---|---|
| `::WCZYTAJ DOKUMENT` (`::WC`) … `::KONIEC CZYTANIA` (`::KO`) | zapis stron od początku taśmy [G 281] |
| `::ARKUSZ: n` (`::AR`), `::NIE DRUKUJ` (`::NI`), `::DRUKUJ: n` (`::DR`) | wymiar arkusza, bez dokumentacji, liczba egzemplarzy [G 281] |
| `::ODWIN TASME` (`::OD`), `::PRZEWIN DO STRONY: i` (`::PR`), `::KONIEC POSZUKIWANIA` (`::KO`) | odszukanie programu do translacji z taśmy [G 282] |
| `::POPRAWIANIE` (`::PO`) | aktualizacja: kopiowanie TMB → TMA [G 283–284] |
| `::USUN STRONY: i - j` (`::US`), `::WSTAW PRZED STRONE: i` (`::WS`), `::STRONA: i` (`::ST`) | operacje na stronach; `*` zamiast `j` = do końca [G 284–285] |
| `::SKRESL WIERSZE: m - n` (`::SK`), `::WYMIEN WIERSZE: m - n` (`::WY`), `::DOPISZ PO WIERSZU: n` (`::DO`) | operacje na wierszach strony, numery rosnąco [G 284–285] |

Tekst z taśmy może zawierać czołówkę translatora (podzieloną na strony) i podlegać translacji: `PROBLEM : POPR, SAKO, PROGRAM` + wejście translatorów 0 = `PCTM (TMC)` [G 282]. Błędy POPR: G Dodatek K (01–21) [G 394–395].

## 2. Czołówka translatora

### 2.1. Ogólna budowa [G 234–235] [pewne]

- Każde zdanie zaczyna się od nowego wiersza i od **zwrotu**; w zwrocie identyfikują **pierwsze cztery litery** (reszta pomijana; stąd `URUCH`, `TRANS`, `NIWELUJ NADMIAR`).
- Parametry po dwukropku, rozdzielone przecinkami; zdanie bez parametrów nie ma dwukropka. Kontynuacja listy w następnym wierszu: ostatnie znaki wiersza `,-` (tak jak w SAKO).
- Znaki nieistotne pomijane; wiersze puste nie są liczone w sygnalizacji błędów; wiersz zaczynający się od `:` to komentarz.
- **Zdania kończące czołówkę**: `KONIEC`, `POBIERZ`, `ZAPISZ`, `TRANSLACJA`. Dokładnie jedno, ostatnie. Po `ZAPISZ` i `TRANSLACJA` następuje program SAKO; po `KONIEC` i `POBIERZ` translator nie tłumaczy źródła. Pozostałe zdania w dowolnej kolejności.
- Wyniki translatora (opisy, błędy) idą na **wyjście symboliczne 0 translatorów** [G 247, 377].

### 2.2. Tabela zdań (G Dodatek I, PDF 391)

Dodatek I dzieli zdania na: związane z translacją (T), związane z wykonaniem (W), kończące (K). „Domyślnie” oznacza zachowanie przy braku zdania [G]. Wszystko ZAM-41, [pewne], chyba że zaznaczono.

| Zdanie | Postać | Znaczenie | Domyślnie | PDF |
|---|---|---|---|---|
| `TRANSLACJA` (K) | `TRANSLACJA [: lista programów z rozdziałami]` | tłumaczy program po czołówce; wynik na bębnie, gotów do wykonania; lista: §2.6 | – | 236, 274 |
| `CHOWAJ SLOWNIKI` (T) | bez parametrów | dołącza do programu wynikowego słowniki (nazwy zmiennych, etykiet, bloków) | słowniki nie są przechowane | 237 |
| `POST MORTEM` (T) | `[: n]`, n = szerokość arkusza | `ZAKO` wypisze post mortem ostatniego rozdziału (§3.4) | 120 | 238 |
| `URUCHAMIANIE` (T) | `[: nr rozdziału]`; skrót `URUCH` | tłumaczy zdania warunkowej translacji (`'`, `?`) w danym rozdziale | bez parametru: we wszystkich; bez zdania: pomijane wszędzie | 239 |
| `BEBEN` (T) | `: k` | pojemność bębna dla translatora i programu (skraca obszar od końca) | cały bęben udostępniony przez system | 242 |
| `PAO` (T) | `: n`, n = adres pierwszego niedostępnego słowa | translacja na inną wielkość PAO niż bieżąca | PAO bieżącej maszyny | 243 |
| `NAZWA` (T) | `: t`, litery i cyfry, zaczyna się od litery, ≤ 6 znaków | nazwa programu; konieczna przy `ZAPISZ`; nie używać nazw zaczynających się od `POC` i `KON` | `PROGPR` | 246 |
| `OPISZ PROGRAM` (T) | bez parametrów | wypisuje plan PAO każdego rozdziału i opis programu | brak opisu | 247 |
| `BIBLIOTEKA` (T) | `: nt, ns [,M]` | biblioteka źródeł (taśma w standardzie SMAD) dla zdań `BIBLIOTEKA`/`PRZESTAW`; otwiera taśmę do czytania | – | 257 |
| `TMB` (T) | `: nt, ns [,{M\|N}]` | stacja taśmy bibliotecznej programów wynikowych (dla rozszerzonych `TRANSLACJA`/`ZAPISZ`) | – | 271 |
| `ZAWARTOSC` (T) | `: nt, ns [,{M\|N}]` | wypisuje na wyjście 0 opis zawartości taśmy bibliotecznej; wykonywane od razu, taśma potem zamknięta | – | 272 |
| `LIKWIDUJ STOP` (W) | bez parametrów | `STOP` staje się zawieszeniem programu (§2.4) | `STOP` kończy program | 251 |
| `KLUCZE` (W) | `[: n1,…,nk]`, 0–23 | początkowy stan rejestru kluczy (§2.4) | zera | 249 |
| `WYMAGANY BEBEN` (W) | `[: n]` | po translacji błąd 210, jeśli wolny bęben < n słów; podstawa `MINIMALIZUJ` | 0 | 255 |
| `MINIMALIZUJ` (W) | bez parametrów | przesuwa program na bębnie tak, że wolny bęben = `WYMAGANY BEBEN`; dla włączania do biblioteki systemu translatorami WYBI/BIB1 | – | 256 |
| `NIWELUJ NADMIARY` (W) | `[: {TAK\|NIE}]` | traktowanie nadmiaru/niedomiaru zmiennoprzecinkowego, szczegóły w [03](03-liczby-i-arytmetyka.md) §7.2 | zdanie bez parametru = `TAK`; brak zdania = `NIE` | 253 |
| `IGNORUJ BLEDY` (W) | bez parametrów | dopuszcza do wykonania program z błędami grupy 2 (§3.1) | program z błędami niedopuszczony | 248 |
| `ZAPISZ` (K) | `: nt, ns, {POC\|KON\|np} [,{M\|N}] [, lista programów z rozdziałami]` | tłumaczy kolejny program SAKO na taśmę magnetyczną (§2.5) | – | 258, 276 |
| `POBIERZ` (K) | `: nt, ns, np, {N\|M} [, a1,…,an]` | przygotowuje program z taśmy (§2.5) | – | 261 |
| `KONIEC` (K) | bez parametrów | kończy czołówkę i translator; zmienia opis programu już na bębnie (§2.5) | – | 265 |

Uwagi do tabeli:

- `NAZWA`: G pisze „nie więcej niż 6 znaków” [G 246], JL „co najmniej 6 znaków” [JL 48] [sprzeczność, prawdopodobnie błąd druku JL; przykłady `PRORK1`, `E7BE1` w G, `WĘDLIN`, `PROG 12` w JL są ≤ 6, ostatni ze spacją].
- `BIBLIOTEKA`, `ZAPISZ`, `POBIERZ` używają nazw stacji `TMA…TMF` identycznych jak w czołówce systemu; stacje `ZAPISZ` i `BIBLIOTEKA` muszą być różne (błąd 235), a także `TMB` ≠ `ZAPISZ` (237) i `BIBLIOTEKA` ≠ `TMB` (238) [G 384].
- `PAO`: JL doprecyzowuje, że parametr to „maksymalny adres PAO zwiększony o 1 przeznaczony dla rozdziału” [JL 47]. Układ PAO i bębna: [G 240–245, rys. 1–2]. Program leży od końca bębna: sekcja startowa, potem rozdziały i ich słowniki w kolejności translacji; wolny bęben od 0 do początku programu jest dla programu wynikowego (`PISZ NA BEBEN OD`) [G 240–241].
- Zdania dozwolone w czołówce `KONIEC`: `OPISZ PROGRAM`, `POST MORTEM`, `NAZWA`, `KLUCZE`, `WYMAGANY BEBEN`, `MINIMALIZUJ`, `NIWELUJ NADMIAR`, `IGNORUJ BLEDY` [G 265]; w czołówce `POBIERZ`: `BEBEN`, `POST MORTEM`, `NAZWA`, `KLUCZE`, `WYMAGANY BEBEN`, `NIWELUJ NADMIARY`, `IGNORUJ BLEDY`; pozostałe są ignorowane lub dają błąd [G 262]. Czołówki `ZAPISZ` i `TRANSLACJA` mogą zawierać wszystkie zdania z grup 1 i 2 Dodatku I [G 259].

### 2.3. Zdania wpływające na semantykę wykonania

**`URUCHAMIANIE` i zdania warunkowej translacji.** Zdanie SAKO poprzedzone `'` lub `?` w normalnych warunkach **nie jest tłumaczone**. Przy `URUCHAMIANIE` (dla danego rozdziału lub wszystkich) jest tłumaczone, tak jakby znaku nie było [G 221, 239–240] [pewne]:

```
A = B + C
'DRUKUJ (2,3) : A          ← tłumaczone tylko przy URUCHAMIANIE; inaczej pomijane
```

**`NIWELUJ NADMIARY`.** `TAK`: niedomiar (|x| < 2^−256, x ≠ 0) daje zero ułamkowe, nadmiar (|x| > (1−2^−38)·2^255) daje ±(1−2^−38)·2^255 bez błędu; `NIE`: błąd wykonania i koniec pracy (§3.2: `ZN`, `ZP`, `ZZ`, przyczyna 77) [G 253]. Reprezentacja i dalsze reguły: [03](03-liczby-i-arytmetyka.md) §7.2. Ustawienie jest zapisywane z programem (`ZAPISZ`) i można je zmienić przy `POBIERZ`/`KONIEC` [G 259, 263].

**`IGNORUJ BLEDY`.** Zob. §3.1: zmienia tylko dopuszczenie programu do wykonania. Źródło nie mówi, co dzieje się ze zdaniem, w którym wykryto błąd; w ZAM-2 „zdania, w których wykryte zostały tego rodzaju błędy nie są przeważnie tłumaczone” [W2 205], więc wykonanie mimo błędów pomija je [wniosek dla ZAM-41].

### 2.4. `KLUCZE`, `LIKWIDUJ STOP` i monitor

Rejestr kluczy ZAM-41 ma **24 pozycje (0–23)** (w ZAM-2: 36) [G 249, 326]. Pozycja jest odczytywana zdaniem `GDY KLUCZ` ([05](05-zdania.md)).

- `KLUCZE : n1,…,nk` ustawia na początku wskazane klucze na 1, pozostałe na 0; `KLUCZE` bez listy = same zera [G 249] [pewne]. Przykład w JL: `klucze: 1, 15, 17, 0, 22` [JL 48].
- W czasie pracy stan zmienia się z **monitora** (konsoli operatora) formułą `n - W - k - b *`, gdzie n = priorytet programu (0 lub 1, z nagłówka `TYTUL`), k = numer klucza (0–23), b = 0/1; gwiazdka (na niektórych klawiaturach `?`) kończy formułę. Maszyna potwierdza wypisaniem 24 pozycji rejestru [G 249–250]. Przykłady: `0-W-17-1 *` (ustaw klucz 17), `0-W-16-0 *` (zeruj klucz 16).
- **`LIKWIDUJ STOP`**: `STOP` przestaje kończyć program; jest tłumaczony na „zawieszenie” (stop dynamiczny), po czym badane jest, czy rejestr kluczy zawiera same jedynki. Program **kontynuuje**, jeśli rejestr jest różny od samych jedynek albo operator zdejmie zawieszenie formułą `n - S *`. Wznowienie następuje od miejsca wskazanego parametrem `STOP` [G 251]. Jedynki można załadować przez `KLUCZE`, formułą `W` w trakcie pracy albo czterema formułami `n-W-5-63 *`, `n-W-11-63 *`, `n-W-17-63 *`, `n-W-23-63 *` (wartość 63 niewyjaśniona; prawdopodobnie ustawia sześć kluczy naraz [wniosek]) [G 251–252]. „Metoda czasochłonna, zaleca się jak najrzadziej stosować”.
- Dla ZAM-41 równoważne w JL: zawieszenie `0 - Z *`, odwieszenie `0 - S *` [JL 55].

### 2.5. Zdania kończące czołówkę

**`ZAPISZ : nt, ns, lok [, M|N]`** [G 258–260]. `lok`: `POC` (od początku szpuli, zawartość pomijana), `KON` (za ostatnim programem), `np` (na miejsce programu `np`; ten i kolejne programy są „wymazane”, w druku „wymagane” [G 259]; JL: usunięty zostaje program i wszystkie za nim [JL 50]). Nazwę zapisywanego programu daje `NAZWA`. Z programem zapisywany jest opis: wymagany wolny bęben, wskaźnik niwelowania nadmiarów, adres końca PAO rozdziału, wskaźnik błędów, początkowy stan kluczy, liczba rozdziałów i słowniki [G 259]. Podczas translacji na bębnie zostaje tylko sekcja startowa, rozdziały idą na taśmę, na koniec kopia sekcji startowej. Przy błędzie przerywającym translację bloki programu są usuwane z taśmy, a taśma zamykana. Pierwszy zapis następuje przy translacji zdania `ZAPISZ`. Biblioteka: szpula wielozbiorowa wg standardu IMM, program = zbiór o nazwie z `NAZWA`, rozdział = całkowita liczba bloków TM po 1024 słowa [G 260]. Jedna szpula = jedna biblioteka.

**`POBIERZ : nt, ns, np, {N|M} [, R…, S…]`** [G 261–264]. Sprowadza na bęben sekcję startową i opis (czwarty parametr obowiązkowy). Lista: `Rn` = rozdział n, `Sn` = słownik rozdziału n, pobierane „w kolejności występowania na taśmie” przed sekcję startową; lista pusta = tylko sekcja startowa, reszta czytana z taśmy w trakcie pracy. Nazwy nie pobiera: pobrany program dostaje `PROGPR`, chyba że jest `NAZWA`. Stan kluczy, `WYMAGANY BEBEN`, `NIWELUJ` — jeśli zdania nie ma, obowiązuje to, co zadał `ZAPISZ`; `KLUCZE` bez listy daje same zera. Program zapisany z błędami nie zostanie dopuszczony, chyba że jest `IGNORUJ BLEDY`. Przykłady: `POBIERZ : TMA,12,PR12,N`, `POBIERZ : TMA,123,PR2,M,-` + `R12, S2, R7, S7`.

**`KONIEC`** [G 265–266]. Dozwolony tylko, gdy ostatnio działającym translatorem w problemie był SAKO (sekcja startowa na bębnie, opis programu w maszynie); w przeciwnym razie błąd 221. Brak zdania = parametr bez zmiany. Przykład z G: pierwsza czołówka `KLUCZE : 4,7 / CHOWAJ SLOWNIKI / POST MORTEM / TRANSLACJA`, druga (przy `PROBLEM : SAKO, PROGRAM, SAKO, PROGRAM, ZAKO`) `KLUCZE : 2 / KONIEC`. Pierwszy `PROGRAM` pracuje z kluczami 4 i 7 = 1, drugi tylko z kluczem 2 = 1, a `ZAKO` wypisze post mortem, bo życzenie z pierwszej czołówki nie zostało zniszczone [G 266].

**Monitowanie** [G 267–268]. Parametry `BIBLIOTEKA`/`ZAPISZ`/`POBIERZ` (stacja, numer szpuli; dla `ZAPISZ`/`POBIERZ` także nazwa programu) można zmienić przy interpretacji zdania, jeśli: (a) ostatni parametr to `M` i (b) na stoliku wciśnięty jest klucz 0. Monitor wypisuje trzyliterowy typ (`ZAP`, `POB`, `BIB`) i parametry, po czym przechodzi w stan czytania. Formaty zmian: `TM nm - nk *` (techniczny numer modułu i kanału, np. `TM16 - 1 *`), `SZ ns *`, `= np *`; można kilka naraz po przecinkach (`0 ; SZ123, = ALFA, TM17-2 *`); sama `*` kończy. Komunikaty błędu: `NIE OTWARTO`, `OTW DO CZYT`, `NIEWL NR SZPULI`, `BRAK MKZ`, `BRAK NAZWY`. Dla interpretera nieistotne (§7).

### 2.6. Komponowanie programów z taśmy bibliotecznej

Rozszerzone `TRANSLACJA` i `ZAPISZ` przyjmują listę `nazwa programu [(R n/m, S n/m, …)]`, rozdzielaną przecinkami: z programu na taśmie `TMB` kopiowane są wskazane rozdziały (`Rn/m` = rozdział m z taśmy jako n w nowym programie; `Rn` = `Rn/n`) lub, bez nawiasu, wszystkie rozdziały i słowniki z zachowaniem numerów. Czołówka musi zawierać `TMB`. Jeśli program źródłowy po czołówce to samo `KONIEC`, program powstaje tylko z rozdziałów bibliotecznych. Ograniczenia: te same maksymalny adres PAO rozdziału i długość sekcji startowej oraz brak błędów w źródłach [G 269–270, 274–277]. Od edycji BCS(A) SO-141 `IDZ DO ROZDZIALU` przyjmuje wyrażenie arytmetyczne całkowite [G 278] (zob. [08](08-podprogramy-i-rozdzialy.md)).

## 3. Diagnostyka

### 3.1. Błędy etapu translacji (G Dodatek G, PDF 377–385)

**Format komunikatu** [G 377] [pewne]. Błędy grupowane są osobno dla każdego rozdziału i poprzedzone `ROZDZIAL n`; kolejność w obrębie rozdziału **nie odpowiada** kolejności w programie. Przy każdym błędzie cztery informacje, „po dwie z każdej strony słowa BLAD”:

1. etykieta, po której wystąpił błąd (lub `POCZ`, jeśli w programie/podprogramie jeszcze żadna nie wystąpiła);
2. względny numer wiersza od tej etykiety; liczone tylko wiersze niepuste (komentarze też); wiersz z etykietą ma numer 0; w parametrze `TEKST`/`TEKST WIERSZY` liczone także wiersze puste;
3. po `BLAD` numer błędu;
4. nazwa podprogramu z gwiazdką (`*NAZ`) lub funkcji M-SAS z kreską (`/…`); w programie głównym `GLOW`, w czołówce `CZOL`; pole wypełniane tylko, gdy potrzebne.

Jeden błąd może pociągnąć następne (np. błędne `CALKOWITE` → zdanie nierozpoznane → błędy typów) [G 378].

**Trzy grupy** [G 248]: (1) ostrzegawcze, nie wpływają na wykonanie; (2) składniowe, nie przerywają translacji, ale program jest niedopuszczony do wykonania (`IGNORUJ BLEDY` to znosi); (3) składniowe, każdy **natychmiast przerywa translację** i program jest bezwarunkowo pominięty. **Źródło nie podaje, który numer do której grupy należy** [pytanie otwarte 1]. Wprost jako ostrzeżenia opisano 215, 216, 223, 226; jako nieprzerywający 71 („translacja przebiega dalej”); jako przerywający 100 („translator nie może kontynuować pracy”) [G 381–384].

Numeracja ma luki (45, 58–69, 103–199, 252–294 [G 378–385]). Struktura i przykłady (nie przepisuję wszystkich 250):

| Zakres | Kategoria | Przykłady (numer, treść skrócona) |
|---|---|---|
| 1–39 | składnia i semantyka zdań SAKO | 1 wiersz > 120 znaków; 2 wiersz nierozpoznany jako zdanie (także: separatorem w `SKOCZ WEDLUG` nie jest przecinek); 4 niepoprawna liczba; 5 nie rozpoznano końca programu; 9 liczba oktalna > 16 cyfr lub cyfra 8/9; 10 `POWTORZ` bez gwiazdki; 20 błędna składnia; 23 argument całkowity, a powinien być ułamkowy; 24 zła liczba indeksów; 25 przekroczony zakres całkowitych w wyrażeniu liczonym przy translacji; 26 więcej gwiazdek niż `POWTORZ`; 27 błędny zakres bloku; 28 liczba elementów `TABLICA` niezgodna z deklaracją; 30 typ ułamkowy, a powinien być całkowity; 31 parametry `POWTORZ` różnych typów; 32 `WROC` w programie głównym; 33 niezadeklarowany `BLOK`/`STRUKTURA`; 34 `F() =` w programie głównym; 35 za duży parametr `KONIEC`/`IDZ DO ROZDZIALU`; 37 element bloku formalnego bez indeksów; 38 ułamkowa liczba przesunięć; 39 brak nawiasu zamykającego |
| 6, 12–19, 40–57, 73–74 | wstawki SAS, M-SAS, biblioteki taśmowe | 12–16 błędy części operacyjnej/adresowej/makrooperacji w `JEZYK SAS`; 17–19 nazwa strony, brak tekstu, błąd odczytu taśmy bibliotecznej; 40–42, 46, 49, 51–53, 55, 56, 73, 74 błędy funkcji M-SAS/maszyny, 43 funkcje nie mieszczą się w PAO |
| 21–22, 71–72, 89–100 | zasoby translatora | 21 zbyt duży `BLOK`/`TABLICA`; 71 zbyt wiele zmiennych całkowitych, dalsze uznane za ułamkowe; 89 za dużo rozdziałów (słowniki liczone jak rozdziały); 99 program nie zmieści się w zadanej PAO; 100 brak miejsca na bębnie |
| 75–78, 95, 98, 101–102 | nazwy i etykiety | 75 etykieta już użyta; 76 powtórzony `PODPROGRAM`; 77 nazwa tablicy już użyta; 78 nazwa wcześniej użyta, deklarowana jako blok; 95 etykieta nie poprzedza zdania; 98 brak deklaracji `BLOK` lub `PODPROGRAM`; 101 nazwa podprogramu = nazwa funkcji języka; 102 po lewej stronie formuły adresowej adres stały |
| 200–206 | czołówka translatora | 200 wiersz nie jest zdaniem czołówki; 201 źle zakończony wiersz; 202 zbędne znaki po końcu zdania; 203 błędny parametr; 204 koniec taśmy w czołówce; 205 po zdaniu kończącym nie wystąpił znak `LP`; 206 niewłaściwy numer w `KLUCZE` |
| 207–251 | taśmy magnetyczne, bęben, `POBIERZ`/`ZAPISZ`/`TMB`/`ZAWARTOSC` | 207 program z taśmy miał błędy formalne; 210 program nie mieści się na bębnie lub wolny bęben za mały (m.in. `WYMAGANY BEBEN`); 215, 216, 223, 226 ostrzeżenia; 218 zły numer rozdziału/słownika w `POBIERZ`; 221 `KONIEC` bez poprzedzającego SAKO; 224 niespełnione `WYMAGANY BEBEN`; 227 błędne parametry `POBIERZ`/`ZAPISZ`; 228–233 stacja/taśma/szpula/miejsce zapisu; 235, 237, 238 kolizje stacji; 236 błąd w liście rozdziałów (pomijane znaki do `)`; przejście przez `LP` → błąd 236); 241 brak programu na taśmie bibliotecznej; 243, 244 niezgodna sekcja startowa/PAO; 248 brak `TMB`; 250 rozdział nie mieści się na bębnie |
| 295, 296 | błąd maszyny | |

Błędy „nie powinny się pojawić przy poprawnej pracy translatora i maszyny”: 40–42, 46, 49, 51–53, 55, 56, 70, 73, 74, 82–85, 93, 94, 97, 222 (79–81 tylko przy dołączaniu nowych funkcji) [G 380–383]. Pełny wykaz tekstów: [G 378–385]; implementator, który chce zachować numerację, powinien go przepisać ze skanu G.

### 3.2. Błędy etapu wykonania (G Dodatek H, PDF 386–390) — pełna tabela

**Format** [G 386] [pewne]: informacja idzie na **aktualne wyjście symboliczne programu**: „dwie litery określające rodzaj błędu, poprzedzone ciągiem kilkudziesięciu gwiazdek” (przykład 64 gwiazdki + `BK` [G 288]). Po zasygnalizowaniu program albo **liczy dalej** (opis podaje wartość funkcji, czasem nieokreśloną), albo jest **zatrzymany** (podaje numer przyczyny zakończenia, §3.3). Ciąg gwiazdek z kodem nie jest wypisywany przez `ZAKO` [G 288].

| Kod | Znaczenie | Zatrzymanie / wartość | PDF |
|---|---|---|---|
| AA | nieznormalizowany argument `ARC` | liczy dalej | 386 |
| AC | argument `ACS`/`ASN` poza dopuszczalnym przedziałem lub nieznormalizowany argument `COS` | liczy dalej | 386 |
| AL | argument `LN` nie jest ułamkowy (zwykle: wartość nieokreślona); także przy potędze ułamkowej (liczonej przez `LN`) | liczy dalej, wartość nieokreślona | 386 |
| AN | argument `ASN` nie jest ułamkowy | j.w. (jak CA) | 387 |
| AP | (386) argument `PWK` nie jest ułamkowy; (387) nieznormalizowany argument `PWK` — kod występuje w druku dwa razy | j.w. | 386–387 |
| AR | oba argumenty `ARC` równe zero | wartość 0 | 387 |
| AS | argument `SIN` nie jest ułamkowy | j.w. | 387 |
| AT | argument `TG` lub `ATG` nie jest ułamkowy | j.w. | 387 |
| AU | argument `ACS` nie jest ułamkowy | j.w. | 387 |
| AV | argument `PWS` nie jest ułamkowy | j.w. | 387 |
| AX | argument `EXP` nie jest ułamkowy (także przy potęgowaniu ułamkowym) | wartość nieokreślona | 387 |
| BC | błędna postać liczby w `CZYTAJ`; przy zmiennej prostej dodatkowo `NG`; przy elemencie bloku natychmiast koniec czytania, może wystąpić `IL` | liczy dalej, wartość nieokreślona | 387 |
| BK | koniec danych w `CZYTAJ` | **stop, przyczyna 62** | 387 |
| CA | argument `COS` nie jest ułamkowy (zwykle zmienna bez wartości) | wartość nieokreślona | 387–388 |
| DL | numer urządzenia w `DOL` poza 0 ≤ n ≤ 31 | **stop, 62** | 388 |
| EX | wartość `EXP` poza zakresem ułamkowych | wartość = argument | 388 |
| IL | przy czytaniu danych liczba liczb przed `*` różna od liczby elementów bloku; po błędzie liczy dalej; zbyt dużo danych może dać wyjście poza PAO i „nielegalny rozkaz” | liczy dalej | 388 |
| LN | argument `LN` ujemny lub zero | wartość = argument | 388 |
| NC | koniec danych w `CZYTAJ OKTALNIE` | **stop, 62** | 388 |
| NG | przy czytaniu zmiennej prostej pobrano `*` zamiast liczby | wartość przypadkowa, liczy dalej | 388 |
| NU | koniec danych w `CZYTAJ WIERSZ` | **stop, 62** | 388 |
| OD | numer w `ODL` poza 0–31 | **stop, 62** | 388 |
| PA | (1) za mała PAO, program się nie rozpoczął; (2) co najmniej jeden argument `ARC` nie jest ułamkowy | (1) **stop, przyczyna 0**; (2) wartość nieokreślona | 389 |
| PC | liczba drukowana nie jest ułamkowa (zwykle zmienna bez wartości) | drukuje zadaną wartość, liczy dalej | 389 |
| QQ | koniec danych w funkcji `CZD` | **stop, 62** | 389 |
| RB | rozdział pobierany z taśmy nie dał się odczytać | **stop, 3** | 389 |
| RN | nie istnieje rozdział o numerze z `IDZ DO ROZDZIALU` | **stop, 2** | 389 |
| SE | numer w `SEL` poza 0–31 | **stop, 62** | 389 |
| TG | w `TG` cosinus równy zeru | wartość 0 | 389 |
| UW | ujemny wykładnik potęgi całkowitej (podstawa całkowita lub ułamkowa) | wynik = podstawa, liczy dalej | 389 |
| XC, XP | patrz XZ | | 389 |
| XT | błędny numer taśmy w zdaniu współpracy z taśmami | **stop, 62** | 389 |
| XZ | błędy XC/XP/XZ przy współpracy z taśmami wg wartości `CHR` (tabela niżej) | | 389–390 |
| ZN | nadmiar zmiennoprzecinkowy; wykonanie przerwane w miejscu błędu | **stop, 77** | 390 |
| ZP | (1) niedomiar zmiennego przecinka, przerwanie; także z funkcji `TG`, `DZD`, `DOD`; (2) w `CZYTAJ OKTALNIE` cyfra 8 lub 9 pominięta | (1) **stop, 77**; (2) liczy dalej | 390 |
| ZZ | dzielenie przez zero ułamkowe | jak ZN (**77**) | 390 |

Zależność XC/XP/XZ od zdania i `CHR` [G 390]: `OTWORZ`: 1 → XZ, 2 → XP, 3 → XC; `ZAMKNIJ`: 1 → XP; `ZNAJDZ`: 1 → XZ, 3 → XC; `POBIERZ`: 4 → XC (przypisanie wierszy „może być przesunięte o jeden” [G 390]).

Obserwacje [wniosek]: (a) w ZP wspomniano „ZP, ZN, ZU”, ale kodu ZU w spisie brak; (b) o dzieleniu całkowitym przez zero Dodatek H milczy ([03](03-liczby-i-arytmetyka.md) §7.3); (c) błąd nadmiaru stałoprzecinkowego (całkowity) nie ma kodu — sygnalizuje go wskaźnik i `GDY BYL NADMIAR`; (d) kody dla indeksów poza zakresem nie istnieją: zakres bloków kończy się „nielegalnym rozkazem” (przyczyna 511, §3.3).

### 3.3. Przyczyny zakończenia programu (G Dodatek L i okolice)

Numer przyczyny wypisuje `ZAKO` w nagłówku post mortem (§3.4). Zakresy [G 287, 386–390, 396–398]:

| Numer | Znaczenie |
|---|---|
| 0 | za mała PAO (kod `PA`) |
| 2 | brak rozdziału (`RN`) |
| 3 | nieczytelny rozdział z taśmy (`RB`) |
| 62 | koniec danych lub zły numer urządzenia symbolicznego (`BK`, `NC`, `NU`, `QQ`, `DL`, `OD`, `SE`, `XT`) |
| 63 | wykonano `STOP`, a w czołówce nie było `POST MORTEM` |
| 77 | nadmiar/niedomiar/dzielenie przez zero ułamkowe (`ZN`, `ZP`, `ZZ`) |
| > 500 | G Dodatek L, niżej |

Dodatek L (PDF 396–398) zawiera numery **501–532** (brak 512 i 528; 504–506 „nie mogą być sygnalizowane w programie SAKO”). Istotne dla interpretera SAKO:

| Numer | Znaczenie |
|---|---|
| 503 | błędne parametry sekcji startowej |
| 507 | dla urządzenia symbolicznego nie określono dekodera |
| 508 | pisanie/czytanie z urządzenia symbolicznego bez `DOL` |
| 509 | `ODL` dla urządzenia bez `DOL` |
| 510 | niewłaściwy dekoder |
| 511 | nielegalny rozkaz lub błędny `SDY`; najczęściej: przekroczenie zakresu bloku, brak `*` w danych bloku (dane poza pamięć), zbyt długi wiersz, złe parametry `POWTORZ` |
| 513 | wyczerpany czas programu |
| 514 | program wyrzucony przez operatora |
| 515, 516, 529 | błędne parametry zdań współpracy z pamięciami pomocniczymi / taśmami |
| 517–520 | błędy `DOL`: niezdefiniowane urządzenie, za dużo urządzeń, błędna definicja, za mały blok na dekoder i podprogram |
| 521, 524, 526 | otwórz UZ; taśma nieotwarta lub otwarta do czytania; taśma systemu zwolniona |
| 501, 502, 522, 523, 525, 527, 530–532 | wstawki SAS (taśma, sumy kontrolne, przesłania, biblioteka systemu, `SDY`, T-etykiety) |

### 3.4. `ZAKO` i POST MORTEM (G 286–291; JL przykłady)

`ZAKO` jest translatorem-narzędziem, wołanym jako zadanie **bezpośrednio po** programie (tylko wtedy SO-141 daje przyczynę zakończenia i wartości zmiennych). Pisze na wyjście 0 translatorów [G 286]. Dwie grupy informacji:

**(a) Przyczyny zakończenia** (zawsze) [G 286–287]:
- `PRZYCZYNA ZAKONCZENIA TRANSLATORA SAKO` — gdy przed `ZAKO` działał translator (np. program niedopuszczony);
- `PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO n` — gdy działał program wynikowy, n = numer przyczyny;
- przy `STOP` z `POST MORTEM` w czołówce zamiast numeru: `STOP etykieta` i numer ostatniego rozdziału (`W ROZDZIALE r`);
- adres przerwania `LR = a`, `POZOSTALO CZASU: t` (t = 8 000 000 oznacza < 1 jednostki; jednostka „nieco ponad jedną sekundę”), informacja, że wskaźnik nadmiaru stałoprzecinkowego był `TAK`.

**(b) Post mortem rozdziału** — warunki [G 289–290]: słowniki dołączone (`CHOWAJ SLOWNIKI`), zdanie `POST MORTEM` w czołówce, sekcja startowa i słowniki na bębnie nienaruszone (lub dostępne na taśmie przy `ZAPISZ`/`POBIERZ`). Bez słowników samo `POST MORTEM` daje tylko numer ostatniego rozdziału. Składa się z:

1. **`SLOWNIK ETYKIET`**: etykiety programu głównego z adresami, potem każdy podprogram: `PODPROGRAM * XYZ adres` (trzy pierwsze znaki nazwy z gwiazdką) i jego etykiety. Wartość `LR` + słownik służą do zlokalizowania miejsca przerwania.
2. **`POST MORTEM`**: zmienne programu głównego, potem zmienne każdego podprogramu. Pozycja: nazwa, adres (dla bloku adres pierwszego elementu), wartość; dla bloku wartości kolejnych elementów, **najwyżej 15** (wg wzoru na obliczanie miejsca w bloku). Typ wartości (całkowita lub ułamkowa) wybierany wg pierwszych wartości.
3. **Zmienne formalne** podprogramu występują pierwsze (w `STR` wszystkie, w `PDM` od `M` do `Z`). Po nazwie i adresie drukowana jest aktualnie podstawiona wartość w trzech postaciach: **adres**, **liczba całkowita**, **liczba ułamkowa** (ułamkowa opuszczana, gdy argument nieznormalizowany), bo `ZAKO` nie zna typu zmiennej formalnej. Dla funkcji formalnej: adres miejsc roboczych, adres podstawionej funkcji aktualnej i adres jej wyników. Nieprzypisanej zmiennej formalnej odpowiada zwykle wartość początkowa **220312** [G 291].
4. `ZAKO` nie wypisuje słowników ani zmiennych podprogramów biblioteki M-SAS dołączonych makrooperacjami [G 291].

Format liczb w post mortem (obserwacja z wydruków) [JL 111, 124, 132 wg wynik.md; G 288]: ułamkowe jako `+x.xxx` (cztery cyfry znaczące), od 10 jako `+x.xxxE+n`, mniejsze od 1 w postaci wykładniczej `+0.400E-1`; całkowite bez znaku i kropki; adresy zmiennych **malają** w kolejności deklaracji (np. `N 15871`, `A 15869`, `B 15867`, `C 15865` w JL [JL 111]; `W 766`, `M 7036`, `IL 7035`, `KH 7034`, `NR 7033` w G). Zmienna pętli `POWTORZ` po zakończeniu ma wartość graniczną, nie o 1 większą (np. `K=5` dla `K=0(1)5`) [JL wynik, wniosek JL].

### 3.5. Błędy translatorów JOM i POPR (Dodatki J, K)

- **JOM** [G 392–393]: 1 błędny zwrot; 2 błędna liczba; `PROBLEM`: 10 > 8 zadań, 11 błędne użycie `() , ; .`, 12 brak translatora w zestawie, 13 parametr WEOT > 15, 14 błędna nazwa zadania; wejścia/wyjścia i `OGRANICZ`: 20 błędny numer, 21 brak podprogramu/dekodera, 22 brak urządzeń, 23 niezgodny dekoder/podprogram/urządzenie, 24 niezamknięta lista, 25 więcej niż jeden parametr dodatkowy, 26 brak wartości ograniczenia; 30 `INFORMUJ`; 99 błąd maszyny; teksty `BRAK KONCA CZOLOWKI`, `BRAK PAO LUB BEBNA`. Zdań `OGRANICZ`, `INFORMUJ`, `WEOT` G nie omawia (zob. [KO 56] dla `OGRANICZ`).
- **POPR/SMAD** [G 394–395]: 01–21 (brak danych na wejściu 2, nieprawidłowy zwrot, zły nagłówek strony, brak strony, wiersz zerowy, nieznaleziony wiersz, błąd maszyny, brak metryki końca dokumentu po `ZKT`).
- **Dodatek I**: tylko lista zdań czołówki (§2.2). **Literatura** [G 399].

### 3.6. Zasady monitowania i komunikaty monitora

Komunikaty monitora (`ZAP`, `POB`, `BIB`, `NIE OTWARTO`, …) i formuły klawiszowe opisano w §2.4–2.5. Komunikaty operatorskie programisty (`: ODWIEŚ I PODŁÓŻ TAŚMĘ, …`) są „zaprogramowane przez programistę” [JL 56]; monitor odpowiada `NIE ROZUMIEM` przy złej formule [JL 56].

## 4. ZAM-2: system operacyjny wg W2 rozdz. 8 (PDF 200–221)

ZAM-2 nie ma czołówek systemu i translatora. Program SAKO jest wprowadzany z taśmy dziurkowanej, przygotowanej na dalekopisie [W2 200] [pewne].

### 4.1. Taśma i dyrektywa L

Są dwie postacie taśmy: `<program>` (rozdział/ciąg rozdziałów `KONIEC [: n]`) i `<program operacyjny>` = dyrektywa L przed każdym rozdziałem, rozdziały oddzielone `KONIEC ROZDZIAŁU` [W2 201]. Dyrektywa L: `L [1] [2] [*] [4] [P] (KL)`, w wierszu **bez spacji** [W2 201–202]:

| Znak | Działanie po wprowadzeniu rozdziału | Klucz K₁ dla zwykłego programu | PDF |
|---|---|---|---|
| `1` | perforator wyprowadza **słownik symboli** (adresy zmiennych, numerów symbolicznych, podprogramów) | 19 | 202, 204 |
| `2` | wyprowadzenie rozdziału w języku maszyny (adresy bezwzględne) | 20 | 202 |
| `*` | wyprowadzenie rozdziału binarnego; z `4` także słownik jako fikcyjny rozdział nr 131066 | 21 | 202–203 |
| `4` | przechowanie słownika w maszynie (warunek dyrektywy J) | 22 | 203 |
| `P` | stop przed wykonaniem programu, tylko po rozdziale końcowym | 34 | 203 |

### 4.2. Procedura wprowadzania [W2 203–205]

Stolik operatora: przyciski OTP, START, STOP; 36 kluczy K₁ numerowanych 0–35 od prawej. Czynności: (1) przygotować taśmę, (2) założyć do czytnika, (3) klucze: program operacyjny → **wszystkie K₁ podniesione**; zwykły program → **klucz 0 opuszczony** plus klucze znaków L (tabela wyżej), (4) OTP. Błędy składniowe wypisywane są perforatorem; zdanie z błędem „przeważnie” nie jest tłumaczone; maszyna zatrzymuje się, START wznawia wprowadzanie. Po ostatnim rozdziale wypisywana jest liczba (podwojona liczba wolnych miejsc bębna), potem wykonanie programu lub stop (ostatnie `P` / klucze); START uruchamia program. Jeżeli były błędy, zwykle nie ma sensu wykonywać programu.

**Program mieszany** [W2 206–207]: rozdziały bez błędów można zastąpić na taśmie rozdziałami **binarnymi** (wydziurkowanymi przez `L*[4]`), tylko w programie operacyjnym; definicje `<program mieszany>`, `<rozdział S>`, `<rozdział końcowy>` [W2 207].

### 4.3. Program awaryjny i dyrektywy

Program awaryjny = ciąg dyrektyw awaryjnych zakończony `Z`; taśma bez spacji; wprowadzany jak program operacyjny; po wprowadzeniu każdej dyrektywy maszyna ją wykonuje; `Z` zatrzymuje maszynę po zregenerowaniu pamięci wewnętrznej do stanu sprzed wprowadzenia (bęben programisty bez zmian) [W2 208–209, 218–219].

| Dyr. | Postać (każdy parametr w osobnym wierszu, `(KL)`) | Działanie | PDF |
|---|---|---|---|
| J | `J` | wypis numeru rozdziału i wartości **wszystkich zmiennych** rozdziału (dla bloku tylko element 0), adresów, adresów podprogramów; parametry podprogramów w trzech postaciach (para rozkazów, całkowita, ułamkowa); wymaga `4` w dyrektywie L | 209–211 |
| O | `adres pw`, `ilość`, `skala`, `0` | liczby ułamkowe z pamięci wewn.; adres parzysty; ilość = podwojona ilość liczb | 212 |
| P | `adres beb`, `ilość`, `skala`, `P` | liczby ułamkowe z bębna; adres podwojony | 212–213 |
| Q | `adres pw`, `ilość`, `17`, `Q` | liczby całkowite z pam. wewn.; adres i ilość parzyste | 213–214 |
| R | `adres beb`, `ilość`, `17`, `R` | liczby całkowite z bębna (dwie z każdego miejsca) | 214–215 |
| M | `adres pw`, `ilość`, `M` | rozkazy w postaci ZAM-2 z pam. wewn. | 215–216 |
| N | `adres beb`, `ilość`, `N` | rozkazy z bębna; adres w nagłówku jako para `a.b` = a·256 + b | 216–217 |
| S | `adres pw`, `ilość`, `S` | wydziurkowanie taśmy binarnej (wprowadzenie odwrotne OTP przy podniesionych K₁; na końcu należy dodziurkować Z) | 217–218 |
| T | `adres beb`, `ilość`, `T` | j.w. dla bębna | 218 |
| Z | `Z` | stop z regeneracją pamięci | 218–219 |

Przykładowy wypis J [W2 211] (program `L1*4P / ROZDZIAL:6 / … PODPROGRAM:LOS(*KOT,K,U)`): pierwszy wiersz `ROZDZIAL 6`, potem `*LOS 22` i parametry `KOT`, `K`, `U` w trzech postaciach, potem zmienne z adresami (`PIES 950`, `R 949`, `W 946`, `Z 944`) i wartościami przeliczonymi na dziesiętne wg ostatniego `USTAW SKALE`.

**Słownik symboli** [W2 220–221]: lewa kolumna symbol, prawa adres w pamięci wewnętrznej; najpierw numery symboliczne, funkcje i podprogramy (`*WP`, `*PWK`; `*??D` = `DRUKUJ`, `*??C` = `CZYTAJ`; symbole `.` i `x` to numery symboliczne wprowadzone przez tłumacza), potem zmienne: programu głównego, potem parametry i zmienne podprogramów; `£…` to zmienne robocze formuł arytmetycznych.

### 4.4. Różnice ZAM-2 ↔ ZAM-41

| Cecha | ZAM-2 | ZAM-41 | Źródło |
|---|---|---|---|
| Sterowanie translacją i uruchomieniem | dyrektywa L, klucze K₁ | czołówki systemu (JOM) i translatora | [W2 202–205; G 223–224] |
| Rejestr kluczy | 36 | 24 | [G 326] |
| Dane programu wynikowego | kod FERRANTI | KW6 (dekodery) | [G 326] |
| Diagnostyka uruchomieniowa | program awaryjny J, O–T, Z, ręczne | `ZAKO`: przyczyna zakończenia, słownik etykiet, post mortem | [W2 208; G 286–291] |
| Słownik symboli | `L1`, `L4` | `CHOWAJ SLOWNIKI` | [W2 202; G 237] |
| Błędy składni | perforator, stop, START | komunikaty Dodatku G na wyjście 0 translatorów | [W2 205; G 377] |
| Zdania sterujące przed programem | brak | wymagane czołówki | [G 326] |
| Program binarny/wykonywalny | rozdziały binarne `L*`; mieszany | program na bębnie / taśmie (`ZAPISZ`/`POBIERZ`) | [W2 206; G 258] |
| `KONIEC ROZDZIALU` | wymagane w programie operacyjnym | zbędne, pomijane | [G 327] |
| Koniec wiersza | CR | LF | [G 326] |
| Zdania skali (`SKALA DZIESIETNA PARAMETROW` itd.) | działają | rozpoznawane i pomijane | [G 326–327] |

Dodatek C G ([02](02-leksyka-znaki-kody.md), [03](03-liczby-i-arytmetyka.md) §9) zawiera także różnice w SAS i w jednostce bębna.

## 5. Przypadki testowe

**T1. Czołówki minimalne.** Przy braku definicji wejść/wyjść 0 przyjmuje się `0 = PCTP (CTP1, DM2C)` i `0 = PPTP (PTP1, DM2P)` [G 232]. Wejście: `TYTUL : PRZYKŁAD 1 ; PROBLEM : SAKO, PROGRAM.` + `TRANSLACJA` + program. Oczekiwane: nagłówek systemu z linią `TYTUL`, translacja, wykonanie, wyniki na perforator.

**T2. Pełny przykład z korpusu JL (program 2)** [JL 110–111]:

```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 2.
chowaj slowniki
post mortem:60
translacja
rozdzial:0
calkowite:n,k
blok(0):n,a,b,c
blok(999):z
111a)k=0
czytaj:n
n=n-1
17)czytaj:a,b,c
z(k)=a◊b/c
k=k+1
gdy k]n:11,inaczej 17
11)strona
tekst wierszy 1:
w a r t o s c i   z b i o r u   z
linia 3
*1)drukuj(5.3):z(k)
linia
powtorz od 1:k=0(1)n
stop 111a
koniec:0
```

Dane (po słowie `dane`): `3`, `4.1`, `5`, `3.1`, `1.2`, `5.02`, `3.5`, `1`, `2.5`, `3`. Oczekiwany wydruk (układ kolumn przybliżony, strona skośna) [JL 111]:

```
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/60
SUPERVISOR = SVC    PAO = 15872    BEB = 42384
PRZYKLAD NR 2
 W A R T O S C I   Z B I O R U   Z
              +6.613
              +1.721
              +0.833
     PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 111A W ROZDZIALE 0 LR= 1273.
     POZOSTALO CZASU: 8000000.
   SLOWNIK ETYKIET.
   111A  1205     17  1213     11  1235      1  1251
      POST MORTEM.
      N 15871                 2
      B 15867  +2.500                      A 15869  +1.000
                                           C 15865  +3.000
      Z 13865  +6.613  +1.721  +0.833  +0.000 (+0.000 … do 15 wartości)
      K 13864                 2
```

Użyteczne są wartości liczbowe; adresy (`LR`, słownik, adresy zmiennych) zależą od realnego kodu maszynowego i **nie** są do odtworzenia przez interpreter [wniosek]. Test pokazuje też: `DRUKUJ(5.3)` daje `+6.613` (zaokrąglenie), `STOP 111A` z `POST MORTEM` drukuje `STOP etykieta`, nie `63` [JL 111; G 287].

**T3. Przyczyna `63`.** Program z `STOP` bez `CHOWAJ SLOWNIKI`/`POST MORTEM`, z `ZAKO`: wydruk `PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 63 LR= 1421.` i `POZOSTALO CZASU: 7999998.` (bez słownika i post mortem) [JL 148 wg wynik.md; G 287]. W JL ten wydruk pojawia się tam, gdzie program nie miał `post mortem` [wniosek JL].

**T4. Przyczyna `514` i błąd `BK`** (G 287):

```
======================================================================
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  514 W ROZDZIALE ..............
0 LR = 1563.
POZOSTALO CZASU: 7999993
======================================================================

****************************************************************BK
======================================================================
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 62 W ROZDZIALE ................
0 LR = 2798.
POZOSTALO CZASU: 8000000.
```

Oczekiwane: `CZYTAJ` po wyczerpaniu danych → na wyjściu programu 64 gwiazdki + `BK`, przyczyna 62. Ciąg gwiazdek z `BK` pisze program, nie `ZAKO` [G 288].

**T5. Pełny post mortem z podprogramami** [G 288–289] (STOP z etykietą `NASTEPNY`):

```
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO STOP NASTEPNY ..................
W ROZDZIALE 0 LR = 1593. POZOSTALO CZASU: 7999993.
SLOWNIK ETYKIET
7 1262  4 1289  5 1299  6 1309  1 1314  3 1503
PODPROGRAM * STR  1594
PODPROGRAM * PDM  1710
2 1757     1N 1763     1WR 1810
POST MORTEM
W  766   0       0       0       0
         0       7       3       0
M  7036  12      2       1       1
         5       1       2       1
IL 7035  3  KH 7034   3   NR 7033        185
WY 7031  1  Z  7030  64   S  7029    1590093
J  7027  1  PTW 7025+8.926  PCH 7023  +6.409E+1
PODPROGRAM * STR
I    1596    23704    220312
WYS  1598    23704    220312
KOH  1600    23704    220312
PODPROGRAM * PDM
A   1712     7036     4201340    +2.859E+45
...
```

Test formatu: trzy postacie wartości formalnych; wartość `220312` dla nieprzypisanych; bloki do 15 wartości [G 290–291].

**T6. `OPISZ PROGRAM`** (przykład 6 JL) [JL 128]: opis rozdziału (`OPIS ROZDZIALU: 0`, `DLUGOSC ROZDZIALU= 885`, `DLUGOSC POLA ZMIENNYCH= 8005`, `POLE WOLNE ZACZYNA SIE OD 2090`, `POLE ZMIENNYCH ZACZYNA SIE OD 7867`, `POLE WOLNE= 5777`) i programu (`NAZWA PRZYK6`, `LICZBA ROZDZIALOW 1`, `WOLNY BEBEN 41096`, `DLUGOSC PROGRAMU 885`, `DLUGOSC SEKCJI START 403`, `MAX ADRES PAO 15872`, `WYMAGANY BEBEN 0`). Wartości zależą od realnego generatora kodu [wniosek].

**T7. `KLUCZE` + `KONIEC`.** Wejście z §2.5 (`PROBLEM : SAKO, PROGRAM, SAKO, PROGRAM, ZAKO;`). Oczekiwane: pierwszy `PROGRAM` widzi klucze 4 i 7 = 1; drugi widzi tylko klucz 2 = 1; post mortem wypisywany [G 266].

**T8. `NIWELUJ NADMIARY`.** Obliczenie dające |x| > (1−2^−38)·2^255: przy `NIE` (lub bez zdania) `****ZN`, stop, przyczyna 77; przy `TAK` wynik ±(1−2^−38)·2^255. Niedomiar: `NIE` → `****ZP`, 77; `TAK` → 0. Dzielenie przez zero ułamkowe → `ZZ`, 77 [G 253, 390; nie wiadomo, czy `TAK` łagodzi `ZZ`, [03](03-liczby-i-arytmetyka.md) §7.3].

**T9. Warunkowa translacja.** `'DRUKUJ (2,3) : Z * 2` — bez `URUCHAMIANIE` zdanie pomijane, z `URUCHAMIANIE` (lub `URUCH : n`) tłumaczone [G 221, 239].

**T10. Format komunikatu translacji** [wniosek co do układu kolumn; zawartość wg G 377]. Dla programu z użyciem niezadeklarowanego bloku, w programie głównym, w wierszu 3 po etykiecie `5)`, G przewiduje:

```
ROZDZIAL 0
5)  3  BLAD 33
```

(nazwa podprogramu dopisywana tylko w podprogramie: `… BLAD 33 *SIN`). G nie podaje wydruku tego komunikatu, więc położenie spacji i znaków nie jest znane.

**T11. `ZP` drugie znaczenie** [G 390]: `CZYTAJ OKTALNIE` z danymi zawierającymi cyfrę 8 lub 9 → `ZP`, cyfra pominięta, pozostałe cyfry tworzą liczbę, program liczy dalej. Podobnie `UW`: potęga całkowita z ujemnym wykładnikiem → `UW`, wynik = podstawa.

## 6. Wskazówki dla implementacji

1. **Co z czołówki ma sens w interpreterze** [wniosek]: `PROBLEM`/`PROGRAM`/`SAKO` jako zewnętrzne środowisko pomijane; wejścia i wyjścia symboliczne 0–15 (kody 16+n dla `DOL`/`SEL`/`ODL`) warto odwzorować jako zbiór strumieni; `TYTUL`/nagłówek systemu opcjonalny.
2. **Odwzorować dokładnie** [pewne wg źródeł]: `NIWELUJ NADMIARY` (TAK/NIE, ±(1−2^−38)·2^255, niedomiar → 0; domyślnie NIE), `KLUCZE` (24 klucze, `GDY KLUCZ`), `LIKWIDUJ STOP` (STOP zawiesza, gdy rejestr kluczy nie jest samymi jedynkami; sensowne tylko w trybie interaktywnym), `URUCHAMIANIE` (zdania `'`/`?`), limit 15 elementów bloku w post mortem, domyślna szerokość 120.
3. **Tryb diagnostyczny** [wniosek]: `POST MORTEM` + `CHOWAJ SLOWNIKI` mogą być jednym przełącznikiem: po zakończeniu wypisać przyczynę zakończenia i wartości zmiennych (nazwa, wartość; adresów interpreter nie ma, więc pomija się je lub drukuje umowne). `STOP etykieta` ma być odróżnialny od przyczyny 63.
4. **Błędy wykonania**: komunikat to dwuliterowy kod poprzedzony **64 gwiazdkami** na bieżącym wyjściu programu [G 288, 386]; podzielić kody na „kontynuuj” (z wartością z tabeli §3.2) i „stop” (z numerem przyczyny 0, 2, 3, 62, 77) i zachować te przyporządkowania. Błąd stałoprzecinkowy: osobny wskaźnik (`GDY BYL NADMIAR`), bez kodu.
5. **Błędy translacji**: format czteropolowy (`ROZDZIAL n`; etykieta/`POCZ`, wiersz względny, `BLAD n`, `GLOW`/`CZOL`/`*NAZ`) [G 377]. Numeracja jest ważna dla zgodności z dokumentacją. Błędy 200–251 dotyczą taśm magnetycznych i bębna; można je pominąć. Gdy interpreter nie ma „sekcji startowej”, grupy 2–3 sprowadzają się do: „program z błędem składni nie jest wykonywany”.
6. **Niedookreślone** [wniosek]: dokładny wygląd tekstów `PRZYCZYNA ZAKONCZENIA…` w niektórych wersjach (szerokość linii `=`: 70 znaków w G), interakcja z wyjściem (kolejność tekstu translatora i programu), wartości adresów w wydrukach.
7. **Ignorować**: monitowanie (`M`), `ZAPISZ`/`POBIERZ`/`TMB`/`ZAWARTOSC`/`BIBLIOTEKA` z taśmami, `PAO`, `BEBEN`, `WYMAGANY BEBEN`, `MINIMALIZUJ`, SMAD, Dodatki J, K, część L poza 62/63/77/511, dyrektywy L i awaryjne ZAM-2 (chyba że projekt ma emulować ZAM-2).

## 7. Pytania otwarte

1. **Grupy błędów translacji.** G dzieli błędy na trzy grupy [G 248], lecz w Dodatku G nie oznaczono, które numery należą do której. Jedynie 215, 216, 223, 226 (ostrzeżenia) i 71 (kontynuacja) są opisane wprost. Czy `IGNORUJ BLEDY` obejmuje np. 20, 23, 24 [G 378–379]?
2. **Brakujące wydruki komunikatów translacji.** W dostępnych źródłach brak przykładu wydruku `ROZDZIAL n … BLAD n` (por. T10); układ kolumn i spacji nieznany.
3. **Dwa `AP` w Dodatku H** (PDF 386 i 387) [G 386–387]: oba dotyczą `PWK` (nie-ułamkowy vs nieznormalizowany argument), przy czym `AP` stoi poza porządkiem alfabetycznym. Odwołanie „jak CA” w opisach, ale `CA` jest wymienione dopiero na 387 (poza kolejnością).
4. **`ZU`** wspomniany w opisie ZP [G 390], ale bez kodu w spisie. Brak też opisu zachowania dla `XC`/`XP` poza tabelą CHR.
5. **Czy `NIWELUJ NADMIARY: TAK` obejmuje `ZZ`** (dzielenie przez zero ułamkowe) [G 253 vs 390]: źródło tylko nadmiar i niedomiar.
6. **Liczba zadań w `PROBLEM`**: 8 [G 228] czy 6 [JL 42] — prawdopodobnie różne edycje SO-141 (G wspomina edycję BCS(A), JL wydruki BCP(Q)).
7. **Długość `NAZWA`**: ≤ 6 [G 246] czy ≥ 6 [JL 48] — zob. §2.2.
8. **Formuły `n-W-k-63 *`** (G 252): wartość 63 niewyjaśniona. Być może ustawia na raz sześć kluczy (np. 0–5, 6–11, … jako jedna grupa) [wniosek].
9. **Czas „POZOSTALO CZASU”**: jednostka „nieco ponad jedna sekunda”, 8 000 000 jako wartość początkowa [G 287]; limit czasu z zdania `OGRANICZ` JOM (nieopisanego w G).
10. **Zdania `OGRANICZ`, `INFORMUJ`, `WEOT`** JOM występują w Dodatku J [G 392], ale nie ma ich opisu w G; nie wiadomo, czy `OGRANICZ` wpływa na wydruk `514`/`513`.
11. **ZAM-2**: W2 rozdz. 8 nie zawiera listy komunikatów o błędach składniowych (G Dodatek G dotyczy ZAM-41); pozostaje do sprawdzenia w innych rozdziałach W2/C1/F2 (poza zakresem tego rozdziału).
12. **Dodatek L**: brakujące 512 i 528 [G 396–397]; znaczenie 504–506 „nie mogą być sygnalizowane”.
