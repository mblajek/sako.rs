# Pytania otwarte — zbiorczo (nacisk: ZAM-41)

Zbiorcza lista niewiadomych i sprzeczności z rozdziałów `sako/02…13`, `zam-41/architektura.md`, `zam-41/rozkazy.md` i `historia.md`. Duplikaty scalono (jedna pozycja, kilka linków). ZAM-2 występuje tylko tam, gdzie wpływa na rozumienie ZAM-41 albo mógłby rozstrzygnąć pytanie o ZAM-41. M22 pominięto.

Numery w nawiasach kwadratowych to identyfikatory źródeł wg `zrodla.md` (G, JL, SB, KO, W2, C1, GZA…) i strony PDF. Skróty linków: `03#13` = `sako/03-liczby-i-arytmetyka.md`, sekcja „Pytania otwarte”, pozycja 13 itd. Oznaczenia pewności jak w README: `[wniosek]`, `[sprzeczność]`, `[jedno źródło]`.

## Legenda priorytetu

- **P1** — blokuje wierną implementację interpretera ZAM-41 (wynik liczbowy, kolejność, semantyka rdzenia języka).
- **P2** — wpływa na rzadkie przypadki, komunikaty, kontrole błędów, formaty wydruku.
- **P3** — historyczne, kosmetyczne, błędy druku, emulator maszyny, ZAM-2 bez wpływu na ZAM-41.

Przy każdej pozycji: **Decyzja** = propozycja dla interpretera (`[wniosek]`, o ile rozdział ją podaje lub wynika wprost z rozdziału); **Rozstrzygnięcie** = jak można by to sprawdzić.

---

## 1. Liczby i arytmetyka

**1.1. Zaokrąglanie czy obcinanie mantysy (stałe `E`, wyniki działań zmiennoprzecinkowych)** — P1
G nie mówi, czy mantysa 38-bitowa jest obcinana czy zaokrąglana; KO podaje tylko `am_z := am_z + pao_z(x)` bez trybu; przykład 0.1 nie rozstrzyga (bit 39 = 0). Linki: `03#2`, `03` §3.1.4, §8.2 (dwuprecyzja), `zam-41/rozkazy.md` (DOZ/MNZ).
- Decyzja: dla stałych — zaokrąglenie do najbliższej (połówka w górę) jako hipoteza; dla działań — jak sprzęt wg KO (`pao_z`), jeśli KO pozwala odtworzyć; oznaczyć flagą konfiguracyjną.
- Rozstrzygnięcie: wydruki maszynowe w JL (PDF 106–135, przykłady 01–07) z wartościami o długich rozwinięciach binarnych (np. `1/3`, `SIN`) — porównać z symulacją obu trybów; opis jednostki arytmetycznej w „ZAM-41. Opis maszyny/MASZYNA UŻYTKOWA” (do znalezienia w sieci).
- Ślad z JL 151 (przykład 12, ok. 100 sumowań wyrazów rzędu 1e7): maszyna drukuje sumy `…46.32395` i `…65.58507`. Symulacja 38-bitowa daje: wszystko zaokrąglane `.32425`/`.58517`, wszystko obcinane `.32376`/`.58504`, **obcinanie w dodawaniu i zaokrąglanie w mnożeniu `.32397`/`.58510` (najbliżej)**. Żaden wariant nie trafia dokładnie (wynik jest czuły też na kolejność mnożeń w potędze, PO 1.16). Wniosek słaby: dodawanie może obcinać [wniosek].

**1.2. Wartość po nadmiarze całkowitym** — P1
G 58, 62: wynik „błędny”, ustawiony wskaźnik nadmiaru; nie wiadomo, czy zawinięcie modulo 2^24 (23 bity + znak), nasycenie czy wartość nieokreślona. Linki: `03#1`, `03` §2.3, §7.1, T29 (`I = 10*8/102`).
- Decyzja (zmieniona przy kompilatorze, 2026-12-06): **obcięcie modułu** od strony najstarszych bitów, znak bez zmian, plus ustawienie wskaźnika: 8 388 607 + 2 = +1, −8 388 607 − 2 = −1. Tak działają rozkazy stałoprzecinkowe KO (`DOA`, `ODA`, `MNM`) [`zam-41/rozkazy.md` §1.1, §2] `[pewne dla rozkazu]`; że translator SAKO tłumaczył działania całkowite na gołe rozkazy, to `[wniosek]` (kodu translatora brak). Wcześniej: zawinięcie dopełnieniowe do 24 bitów (dawało zmianę znaku, np. 8 388 607 + 2 = −1).
- Rozstrzygnięcie: wydruk z przekroczeniem w JL/G (szukać po `BYL NADMIAR`); KO — opis mnożenia/dodawania stałoprzecinkowego (czy wynik jest obcinany sprzętowo).

**1.3. Zaokrąglanie ujemnych połówek przy konwersji ułamkowa → całkowita (`I = −7.5`)** — P1
G 62 ilustruje tylko dodatnie (`7.5 → 8`). Linki: `03#3`, `03` §6.3.
- Decyzja: symetrycznie względem zera (−7.5 → −8) albo „floor(x+0.5)” (−7.5 → −7) — brak podstaw; domyślnie połówka od zera, flagą przełączalne.
- Rozstrzygnięcie: przykład w JL z ujemną wartością przypisywaną do całkowitej; testy na zachowanie `DRUKUJ` nie pomogą. Inaczej: brak źródeł.

**1.4. `ENT` dla liczb ujemnych** — P1
G 304: „część całkowita … bez zaokrąglenia”; KO 72 definiuje „część całkowitą liczby ujemnej” jako obcięcie ku zeru, ale dla opisu rozkazów. Linki: `03#8`, `03` §6.4, `04#5`.
- Decyzja: obcięcie ku zeru (zgodnie z „bez zaokrąglenia” i KO 72) `[wniosek]`; analogicznie znak `MOD` dla ujemnych (G 303) — reszta z dzielenia obciętego.
- Rozstrzygnięcie: wydruk z `ENT(-x)` lub `MOD` ujemnych w JL; „Kompendium” KO — opis rozkazu zamiany na całkowite.

**1.5. Dzielenie przez zero i `NIWELUJ NADMIARY`** — P2
Błąd `ZZ` [G 390] vs wartość maksymalna; czy `NIWELUJ NADMIARY : TAK` obejmuje `ZZ` (G 253 mówi tylko o nadmiarze i niedomiarze). Dla całkowitych `MOD`/`DIV` G 303: nadmiar i wynik 0, bez `ZZ`. Linki: `03#7`, `10#5`, `04#13`, `03` §7.3.
- Decyzja: ułamkowe `/0` → `ZZ` zawsze (NIWELUJ go nie obejmuje); całkowite `/0` → wskaźnik nadmiaru, wynik 0 `[wniosek]`.
- Rozstrzygnięcie: wydruk post mortem z `ZZ` (JL); opis OBS/komunikatów w „Oprogramowanie”.

**1.6. Niedomiar (wykładnik < −255) — zero czy skok `LR:=4`** — P2
KO: „|am_w|>255 → LR:=4”; JL 49: niedomiar to osobny przypadek (zero przy `niweluj: TAK`). Linki: `zam-41/rozkazy.md` pyt. 9, `03` §7.2.
- Decyzja: `NIWELUJ: TAK` → zero; `NIE` → komunikat niedomiaru `[wniosek]`.
- Rozstrzygnięcie: JL 49 (obraz strony) i wydruk z komunikatem niedomiaru; KO — opis wyjątku.

**1.7. Znak i zero zmiennoprzecinkowe (bit 24, „−0”)** — P2
Znormalizowane zero `u=+0, w=−255` — bit znaku wykładnika 0 czy 1 [KO vs JL 49 rys.]; znak zera wyniku DOZ/ODZ; ujemne zero ułamkowe `-0.` [G 29]. Linki: `zam-41/architektura.md` pyt. 9, `zam-41/rozkazy.md` pyt. 8, `03#11`.
- Decyzja: jedno kanoniczne zero (`+0`, wykładnik najmniejszy), porównania `GDY` traktują ±0 jako równe `[wniosek]`.
- Rozstrzygnięcie: obraz JL 49 (dwuznaczny rysunek); G 29 (tabela transpozycji zera).

**1.8. Rys. 4 w G (PDF 31) — bit znaku mantysy dla 0,1** — P3
Rysunek: bit znaku = 1 („m(−)”), tabela G 29: `3146.3146…` (plus) `[sprzeczność]`. Link: `03#4`. Rozstrzygnięcie: obraz strony G 31 i G 29.

**1.9. Dolna granica zakresu ułamkowych** — P3
G: 2^-256 vs KO ≈ 2^-255(1−2^-38) ≈ 2·10^-77. Link: `03#5`. Decyzja: KO (wynika z formatu).

**1.10. Zakres literału całkowitego, dodatnie/ujemne** — P2
SB: ≤ 7 cyfr; G: ≤ 8 388 607 (2^23−1). Link: `03#10`. Decyzja: G. Rozstrzygnięcie: tylko SB może być nietypowym wydaniem translatora.

**1.11. `62`, `551`, `0` bez kropki jako ułamkowe w programie** — P2
JL 73 vs G 25, 129: dozwolone w programie czy tylko jako dane? Link: `03#6`. Decyzja: w programie bez kropki = całkowite; w danych `CZYTAJ` do zmiennej ułamkowej — konwersja `[wniosek]`. Rozstrzygnięcie: przykłady JL z `CZYTAJ`.

**1.12. Dwuprecyzja (`DOD`/`MND`/`DZD`, `CZD`, `DRD`, `ABD`)** — P2
Normalizacja i zaokrąglenie do 84 bitów niezdefiniowane; wartość `S` w przykładzie DRD ma 20 cyfr oktalnych [G 319]. Linki: `03#12`, `03` §8, `04#5` (cel `ABD`). Decyzja: implementować na końcu; poza rdzeniem. Rozstrzygnięcie: biblioteka SAKO/SAS (Część III „Biblioteka”).

**1.13. Błędy druku w wartościach (`a_4` w C1 `15384`, `a_10` w W2 `34359 748368`)** — P3 (ZAM-2)
Link: `03#13`. Wartości z 2^k, obrazu stron nie sprawdzano.

**1.14. Skale ZAM-2 (`USTAW SKALE` jako stan globalny; literał całkowity ≤ 5 cyfr vs 131071)** — P3
Linki: `03#9`, `03#14`, `12#4–5`. Tylko ZAM-2; nie wpływa na ZAM-41. Rozstrzygnięcie: brak pełnych źródeł (notatki C1/W2).

**1.15. Argumenty nienormalizowane w działaniach ułamkowych** — P3
KO 76–78: `MNZ` z nienormalizowanym argumentem daje 0, `DZZ` z nienormalizowanym dzielnikiem skacze do `LR:=5`, `DOZ`/`ODZ` mają ograniczoną dziedzinę. Translator SAKO produkuje tylko liczby znormalizowane, więc `Flt48` liczy argumenty nienormalizowane wg wartości (`from_words` zachowuje słowa). Link: `num/flt48.rs`. Rozstrzygnięcie: potrzebne dopiero w emulatorze.

**1.16. Kolejność mnożeń w potędze o wykładniku całkowitym** — P3
G 49–50: „iloczyn p2 razy”; nie wiadomo, czy sekwencyjnie, czy przez kwadraty (inne zaokrąglenia). Decyzja: sekwencyjnie `[wniosek]`. Rozstrzygnięcie: wydruk z potęgą ułamkową o dużym wykładniku w JL/G.

---

## 2. Wyrażenia

**2.1. Wiązanie jednoargumentowego minusa i priorytet `-`/`+`** — P1
G 56–57: `- 2 - 3` = `-(2-3)`; `a+b-c` = `a+(b-c)` (rozdz. 11 §3). Gramatyka W2 (def. 27) i JL §8.2.9 (jeden poziom) wiążą inaczej. Linki: `04#2`, `04#6`, `11#11`, `12#1`.
- Decyzja dla ZAM-41: reguła G dosłownie (minus obejmuje całą sumę po nim) `[jedno źródło]`; implementować w parserze jako tryb dialektowy.
- Rozstrzygnięcie: wydruk z wartością takiego wyrażenia (żaden znany); sprawdzić, czy jakikolwiek przykład JL używa `- a - b`.

**2.2. Mnożenie i dzielenie: jeden czy dwa poziomy** — P1
G: `A ◊ B/C ◊ D` = `(A◊B)/(C◊D)` (dzielenie wiąże słabiej niż mnożenie); C1/W2/gramatyka: dwa poziomy; JL §8.2.9: jeden `[sprzeczność]`. Link: `04#3`. Decyzja: G (dwa poziomy: `◊` ściślej niż `/`). Rozstrzygnięcie: JL 82 (obraz) i przykład wyrażenia z `◊` i `/` bez nawiasów w wydruku JL.

**2.3. Kolejność obliczania operandów i indeksów lewej strony** — P1
Kolejność lewa→prawa vs prawa→lewa ma znaczenie dla funkcji z efektami (`SEL`, `CZD`) i przy nadmiarze/zaokrągleniu. Linki: `05#P3`, `04#12`. Decyzja: lewa→prawa; indeksy lewej strony po prawej stronie `[wniosek]`. Rozstrzygnięcie: brak źródeł (ew. kod translatora w „Oprogramowanie”).

**2.4. Funkcje standardowe ZAM-41: `ARC`, `PWK`, `MOD`, `ABD`, `SUM`/`ILN`** — P2
Zakres `ARC` ([0,2π) wg G 302 — czy tak w ćwiartkach), dziedzina `PWK` dla ujemnych vs błąd `AP` (G 300 vs 386–387), wartość końcowa zmiennej sterującej `SUM`/`ILN` i `ILN = 0` jako błąd druku. Linki: `04#5`, `04#12`, `10#3`. Decyzja: `PWK(x<0)` → błąd `AP`; `ILN` zaczyna od 1. Rozstrzygnięcie: biblioteka funkcji (Część III), wydruki JL z `ARC`.

**2.5. Zbędne nawiasy „czynią zapis błędnym” (JL 83)** — P3
Przeczy G 58, C1 43, W2 109 — prawdopodobnie błąd druku. Link: `04#10`. Decyzja: nawiasy zbędne dozwolone.

**2.6. Znak `◇` w G 206, 210, 217; znaki `[`, `]` (przypisanie logiczne vs `>`)** — P2
Link: `04#1`, `04#11`, `02#2`. Decyzja: `◇` = `◊`. Rozstrzygnięcie: obrazy stron G 206, 210, 217.

**2.7. Limity: głębokość nawiasów, liczba argumentów, długość wyrażenia; czy zdanie przypisania można przenosić `,-`** — P3
Link: `04#4`. Decyzja: bez limitu poza 120 znaków wiersza.

**2.8. `LOG`, `TG`/`TNG`, `DIV`, `SKL` w przykładach C1/W2 vs tablica funkcji** — P3 (ZAM-2). Link: `04#9`.

**2.9. ZAM-2: zero ze znakiem w `GDY`, `A*B` dla ujemnego `B`, negacja bez nawiasów** — P3 (może rozstrzygnąć ZAM-41 tylko pośrednio). Linki: `04#6–8`, `12#2`.

**2.10. Funkcje elementarne `funcs = correct`: wartości i zakresy błędów** — P2
Brak w G: wartość po błędzie `AC` (`ASN`/`ACS` poza `[-1,1]`; przyjęto wartość = argument), niedomiar `EXP` (X ≲ −177; zwracany `Underflow` = `ZP`, do polityki `NIWELUJ`), kod i wartość błędu potęgi ułamkowej (`LN`/`EX` z wartością = podstawa vs `AL`/`AX`), zaokrąglenie `ARC` tuż poniżej 2π, ścisły remis zaokrąglenia dla potęgi o wykładniku całkowitym zapisanym jako ułamkowy (`X * 3.` liczone przez `exp/ln`; dla całkowitych użyć `Flt48::pow_int`). Linki: `04#5`, `10#3`. Decyzja: jak w komentarzach `num/elem.rs`. Rozstrzygnięcie: biblioteka funkcji (Część III), wydruki z `EXP` na granicy zakresu.

---

## 3. Zdania sterujące

**3.1. Dojście do `KONIEC` bez `STOP`** — P1
G 107: `STOP` musi być ostatnim wykonywanym zdaniem; nie ma zachowania przy dojściu do `KONIEC`. Link: `05#P1`. Decyzja: traktować jak `STOP` z komunikatem/przyczyną zakończenia z Dodatku L lub błędem wykonania `[wniosek]`. Rozstrzygnięcie: Dodatek L (G 396–397, nie sprawdzano pod tym kątem) — „PRZYCZYNA ZAKONCZENIA”.

**3.2. `POWTORZ`: kolejność inicjalizacji przy wspólnym `* *)`, wartość zmiennej po zakończeniu** — P1
Kolejność `i = j` przy zależnych parametrach (zewnętrzna vs wewnętrzna). Linki: `05#P6`, `05` §6.3–6.4. Decyzja: zgodnie z definicją przez rozwinięcie (G 91): zewnętrzna pierwsza. Rozstrzygnięcie: przykład JL z podwójną pętlą o zależnym zakresie.

**3.3. `SKOCZ WEDLUG`: zakres numeru** — P2
G 89 „nie większą od ilości etykiet” (0..n czy 0..n+1); poza zakresem „nieokreślony”. Link: `05#P4`. Decyzja: 0..n; poza zakresem — błąd wykonania `[wniosek]`. Rozstrzygnięcie: przykłady G 50–90, wydruk JL.

**3.4. Zasięg unikalności etykiet (program, rozdział, podprogram)** — P2
Błędy 75/95 [G 380–381] milczą. Linki: `05#P2`, `11#12`. Decyzja: unikalność w obrębie rozdziału/podprogramu, jak ZAM-2 `[wniosek]`.

**3.5. `STOP etykieta` bez etykiety w programie; `STOP NASTEPNY`; `KONIEC:O` w SB** — P3
Linki: `05#P9`, `05#P13`. Decyzja: `O` = zero; `STOP` bez parametru to błąd składni (stała `STOP_WITHOUT_LABEL_ALLOWED`).

**3.6. Zakres kluczy i numeracja bitów rejestru kluczy (klucz 0 = który koniec)** — P3 (interfejs operatora). Link: `05#P8`, `10#8`.

**3.7. Pusty element listy `e1,,`, `GDY` z `]`** — P3. Linki: `05#P10`, `05#P11`.

**3.8. ZAM-2: czy `OD α` w `POWTORZ` ma znaczenie** — P3 (G 92: w ZAM-41 nieistotne). Link: `05#P5`, `12#10`.

---

## 4. Wejście/wyjście i formaty

**4.1. Zaokrąglanie przy `DRUKUJ` (połówka, ujemne), cyfry znaczące > 12** — P1
„Sensownych cyfr 12” [G 114]; przeliczenie binarny → dziesiętny przez 12-cyfrowe obcięcie to hipoteza; brak przykładu wartości w połowie. Linki: `07#10`, `07#11`, `07#14`. Decyzja: konwersja do 12 cyfr dziesiętnych z zaokrągleniem, dalsze cyfry = zera `[wniosek]`. Rozstrzygnięcie: wydruki JL z `(20,20)` i wielkimi liczbami; opis programu konwersji w „Oprogramowanie”.

**4.2. `DRUKUJ (4): -4321` — spacja zamiast minusa w druku G 112** — P2
Link: `07#1`. Decyzja: reguła (`-4321`), błąd składu. Rozstrzygnięcie: obraz G 112.

**4.3. `DRUKUJ (0,3): 0.02` → `␣+.020` vs reguła `+.020`; `a1=0` i przepełnienie** — P2
Linki: `07#2`, `07#12`, `07#13`. Decyzja: reguła wg rozdz. 07 §2.3; przy `a1 = 0` jedna pozycja znaku przed kropką. Rozstrzygnięcie: obraz G 114; wydruki JL z `(0,n)`.

**4.4. Przykład `TEKST`: brak spacji przed `123`; kod 48 w `DRUKUJ WIERSZ` (120 jedynek)** — P2
Linki: `07#3`, `07#4`. Decyzja: pierwsza spacja linii pochłaniana po `LINIA` jest niepewna — implementować regułę, test G 123 oznaczyć jako sporny. Kod 48 = cyfra `0` wg G 293–294 (druk przykładu błędny). Rozstrzygnięcie: pliki `tests/from-books/programy/g-123-*`, `G-127-*`; obrazy G 123, 127.

**4.5. Dane `CZYTAJ`: token liczby, spacje w liczbach oktalnych, `1 000`, reszta wiersza po liczbie, `B = 7.3`** — P2
Linki: `07#6–8`, `07#5`. Decyzja: spacja rozdziela liczby dziesiętne; w oktalnych spacje po kropkach ignorowane; liczba kończy się na pierwszym znaku do niej nienależącym [G 313]. Rozstrzygnięcie: `tests/from-books/programy/g-130-*`, `g-136-*`, JL (dane przykładów).

**4.6. Ujemne zero w `DRUKUJ`, formaty poza zakresem (`a3 > 12`, `a1/a2` ujemne), wykładnik trzycyfrowy** — P2
Linki: `07#9`, `07#12`, `07#14`. Decyzja: błąd `PC` (jedyny w Dodatku H) `[wniosek]`.

**4.7. Brak danych / brakująca gwiazdka (`BK`, `NC`, `NU`), `TEKST` ze znakami spoza KW6** — P2/P3
Linki: `07#17`, `07#18`. Decyzja: koniec danych → przyczyna 62.

**4.8. `SEL`/`DOL` — gdzie trafia wydruk po zmianie urządzenia** — P3. Link: `07#19`. Decyzja: jedno wyjście.

**4.9. Rozbieżności SB ↔ G w formatach (plus przy całkowitych, pole wykładnika)** — P3. Link: `07#15`. Decyzja: G (zgodne z JL).

**4.10. Układ wydruku końcowego/nagłówka (`ZAM 41 - SO 141…`, `SLOWNIK ETYKIET`, `POST MORTEM`)** — P2. Linki: `07#20`, `10#2`. Rozstrzygnięcie: wydruki JL (sekcje Wynik w `tests/from-books/programy/jl-*.sako.md`) są jedynym wzorcem.

**4.11. ZAM-2: zbyt małe pole `DRUKUJ`, szerokość `L+1`** — P3. Link: `07#21`.

**4.12. Konwersje dziesiętne (`num/decimal.rs`): 12 vs 11 cyfr, zakres całkowitych z `E`, błąd dla ułamkowej → całkowita** — P2
Linki: `07#10`, `07#8`, `03#1.10`. (a) Algorytm 07 §8.3 (a) z 12 cyframi znaczącymi nie spełnia F6/G 114 (`-3.15` przy `a2=1` → `-3.1`, bo wartość binarna 3.15 to ok. 3.14999999999x); kod używa 11 (stała `SIGNIFICANT_DIGITS`) i spełnia wszystkie F1–F11, E1–E5, J1–J8. (b) Literał `99999999E0` (całkowita z wykładnikiem) nie jest ograniczony do 8 388 607. (c) Dane `CZYTAJ`: poza zakresem lub zła postać zawsze `BC`; ułamkowa do zmiennej całkowitej też `BC` (G nie podaje kodu). (d) Ujemna liczba zaokrąglona do zera drukuje `-0.00`. (e) Wykładnik dziesiętny ≥ 100 w wydruku niemożliwy w zakresie liczb (max ±78).

---

## 5. Deklaracje i pamięć

**5.1. Wartość niezainicjowanych zmiennych i bloków** — P1
G 58: „wartości przypadkowe”; błędy `PC`/`AL` z nieznormalizowanych słów. Link: `06#P2`. Decyzja: zera + opcjonalne ostrzeżenie `[wniosek]`. Rozstrzygnięcie: post mortem JL (wartości zmiennych nieprzypisanych), np. `220312` w G 289 (`08#8`).

**5.2. `STRUKTURA` z mniejszą liczbą indeksów; tablice jako argument; zmiana pola** — P2
Linki: `06#P1`, `06#P14`, `06#P15`. Decyzja: dopełnianie nie dozwolone („opuszczenie indeksu nie jest zerem”); implementować ścieżkę z przykładów G 79–83.

**5.3. Kontrola zakresów indeksów (stałe poza zakresem, `A(1-7)`; ZAM-2)** — P2
Linki: `06#P3`, `06#P4`, `09#5`. Decyzja: błąd translacji dla stałych, brak kontroli dla zmiennych indeksów w wykonaniu (jak kod XYZ) `[wniosek]`.

**5.4. Adresy zmiennych i kolejność rezerwacji (post mortem adresy malejące, luki 7032/7028, `W` na 766)** — P3 (wpływa tylko na zgodność wydruku post mortem). Link: `06#P5`.

**5.5. Limity: wielkość bloku (błąd 21), liczba zmiennych całkowitych (71), listy identyfikatorów (22)** — P2
Link: `06#P7`. Rozstrzygnięcie: G 379–380 (wartości niepodane); SB 96; ew. ograniczenia pamięci bębna.

**5.6. Błędy druku w przykładach (`TABLICA 1,2 : A`, `TABLICA OKTALNA`, `A(1)=77.77.77.00.1`)** — P3. Linki: `06#P8–P10`, `06#P12–P13`.

**5.7. Rozmiar bloku całkowitego ZAM-2 (półsłowa)** — P3. Link: `06#P6`.

---

## 6. Podprogramy i rozdziały

**6.1. Rekurencja** — P2
Brak zakazu/zezwolenia; model statyczny wyklucza. Link: `08#1`. Decyzja: niedozwolona (błąd) `[wniosek]`.

**6.2. Niezgodność liczby argumentów; pusta lista wyników; parametr-blok przekazany jako zmienna** — P2
Linki: `08#5`, `08#7`, `08#13`. Decyzja: błąd translacji przy zbyt wielu; zbyt mało — kropki (pominięcie) `[wniosek]`. Rozstrzygnięcie: G 181–186, 195.

**6.3. Typ wartości funkcji (`CALKOWITE : SA( )` w podprogramie), nazwa lewa w `n ( ) = a`** — P2
Linki: `08#3`, `08#4`. Decyzja: typ wynika z deklaracji w programie wołającym.

**6.4. Pole przekazywane poza blok (G 206: 56 elementów dla bloków po 28)** — P3. Link: `08#2`.

**6.5. `IDZ DO ROZDZIALU` z wyrażeniem arytmetycznym (od edycji BCS(A))** — P2. Link: `08#14`. Decyzja: dopuścić wyrażenia (edycja z G).

**6.6. Dwukropek po `PODPROGRAM`, `WROC` w gramatyce W2, biblioteka a `KONIEC`** — P3. Linki: `08#6`, `08#10`, `08#15`.

**6.7. Limity: parametry, poziomy wywołań** — P3 (JL: ≤ 50 rozdziałów). Link: `08#12`. ZAM-2: brak W2 rozdz. 5 w dostępnych źródłach — `08#11`.

---

## 7. Bęben i taśmy magnetyczne

**7.1. Co czyta pierwsze `POBIERZ` po `ZNAJDZ`/`OTWORZ` (MEP)** — P2
Link: `09#1`. Decyzja: `ZNAJDZ` ustawia głowicę za MEP; `POBIERZ` czyta blok danych nr 1 `[wniosek]`. Rozstrzygnięcie: T7 (rozdz. 09), JL przykłady z taśmą.

**7.2. Skutki błędów `XC`/`XP`/`XZ`/`XT` i `CHR` po końcu taśmy; wieloszpulowy cykl; `MKS` w `POBIERZ`** — P2
Linki: `09#6`, `09#12`, `09#13`. Decyzja: `CHR` ustawiane wg mapy G 389–390; `XC`/`XP`/`XZ` to błędy miękkie (program bada `CHR`, jak w przykładach G), przełącznik `TAPE_ERROR_IS_FATAL`; `XT` kończy program (przyczyna 62).

**7.3. Rozmiar bloku (1024 słowa danych vs 2048), nazwa zbioru (4 vs 18 znaków), numery stacji i czołówka** — P2
Linki: `09#9–11`. Decyzja: 1024; nazwa 4 znaki (G). Rozstrzygnięcie: KO 118–120 (format MEP) vs G 157–159.

**7.4. Adresy bębnowe: kontrola zakresu, typy mieszane przy przeliczaniu adresów (Dodatek C)** — P3. Linki: `09#5`, `09#7`, `12#9`.

**7.5. `POSUN`, błędy druku T1/T4 (1553 vs 1552)** — P3. Linki: `09#2–4`, `09#8`; `09#14` (ZAM-2 bez taśm).

**7.6. Pojemność szpuli w słowach** — P3
Źródła nie podają. Decyzja: 3 300 000 słów danych (ok. 10 mln znaków, KO 32), `DEFAULT_TAPE_WORDS`; przekroczenie daje `CHR = 1`.

**7.7. `POBIERZ` z sumą bloków TM różną od rozmiaru bloku** — P3
G 171 wymaga zgodności, skutku nie opisuje. Decyzja: własny błąd wykonania.

**7.8. `OTWORZ a,*` na pustej taśmie lub bez MKZ** — P3
G 162: „poprawność zależy od MKZ”. Decyzja: `CHR = 3`.

**7.9. `POSUN` i `POBIERZ a,n` poza końcem taśmy** — P3
Oryginał przewinąłby do końca; skutek nieopisany. Decyzja: własny błąd wykonania.

---

## 8. System, translator, czołówka, błędy

**8.1. Grupy błędów translacji, `IGNORUJ BLEDY`, brak wydruku komunikatów translacji** — P2
G 248 dzieli błędy na trzy grupy bez przypisania numerów. Linki: `10#1`, `10#2`, `10#4`, `10#12`. Decyzja: lista kodów z Dodatku G 378–382; `IGNORUJ BLEDY` pomija tylko ostrzeżenia (215, 216, 223, 226) i 71 `[wniosek]`. Rozstrzygnięcie: wydruk JL z błędem translacji (`BLAD n`) — nie znaleziono; szukać dodatkowych egzemplarzy.

**8.2. `PROBLEM` — 8 zadań (G) vs 6 (JL); `NAZWA` ≤ 6 vs ≥ 6; formuły `n-W-k-63 *`; edycje SO-141 (BCS(A) vs BCP(Q))** — P3
Linki: `10#6–8`. Decyzja: G; różnice przypisane edycjom.

**8.3. `POZOSTALO CZASU`, `OGRANICZ`/`INFORMUJ`/`WEOT` JOM** — P3. Linki: `10#9`, `10#10`.

**8.4. Dwa `AP` w Dodatku H, `ZU`, brakujące 512 i 528 w Dodatku L** — P3. Linki: `10#3`, `10#4`, `10#12`. Rozstrzygnięcie: obrazy G 386–387, 396–397.

**8.5. Czołówka a program; gramatyka ZAM-41 niezapisana w G (wnioskowana z Dodatku D)** — P2
Linki: `11#1`, `11#14`. Decyzja: parser wg rozdz. 11 §3; `TEKST WIERSZY` z końcowym `:`; `TABLICA OKTALNA` z `*` jak w rozdz. 06. Rozstrzygnięcie: Dodatek D (G 326–329) obrazy.

---

## 9. Leksyka i kody

**9.1. Limit wiersza ZAM-41: 120 (G 17, 378) czy 128 (SB 96); czy liczą się spacje** — P2
Link: `02#1`, `12#6`. Decyzja: 120 znaków istotnych (spacje nie liczą się).

**9.2. Pary znaków równoważnych (`'`/`?`, `]`/`>`), znak `<` (kod 16), LF wewnątrz `TEKST`** — P2
Linki: `02#2`, `02#3`, `02#10`. Decyzja: `<` jest wypisywany w `TEKST`; LF = koniec wiersza także w tekście `[wniosek]`.

**9.3. Granica komentarza w danych (`=`, `:`, NL vs `:`, `-`, wielowierszowość); dwukropek po etykiecie** — P2
Linki: `02#4`, `02#5`, `12#7`. `[sprzeczność]` G vs W2. Decyzja: G (`=` `:` NL) dla ZAM-41.

**9.4. Glify w tablicy KW6 (wiersze 12 i 61), „24 litery” (JL 66), skracanie zwrotów, `W`=13 przy `Y` w Ferrantim** — P3. Linki: `02#6–9`. Rozstrzygnięcie: obraz G 295.

**9.5. ZAM-2: kolizja mnożenia `x` ze zmienną `X`** — P3. Link: `11#11`/`11#7`, `12#8`.

---

## 10. Wstawki SAS i podprogramy w kodzie maszynowym

**10.1. Kodowanie rozkazu w słowie wstawki, układ pamięci, wejście/wyjście z wstawki** — P2
Linki: `13#4`, `13#11`, `13#10`. Decyzja: wstawka wykonywana w kolejności jak zdanie; kodowanie wg `zam-41/rozkazy.md`.

**10.2. Maska `=7777` w `SIN` (G 356); `JEZYK SAS` — rozszerza czy zastępuje listę; P06–P31 we wstawce** — P3
Skutek uboczny listy kumulatywnej (przy `SAS_LIST_CUMULATIVE`): etykieta o nazwie zmiennej z listy dowolnej wcześniejszej wstawki daje błąd 14 także we wstawce odległej od tamtej (`work/review4/c3.sako`).
Linki: `13#3`, `13#5–7`. Rozstrzygnięcie: obraz G 356.

**10.3. Brak: Część III „Biblioteka” — lista argumentów makrorozkazów numerycznych** — P3 (czytane tylko dla pełnej biblioteki). Link: `13#8`.

**10.4. Wykonanie wstawki SAS bez emulatora ZAM-41** — P2
Interpreter nie ma kodu maszynowego zdań SAKO, a treść wstawek w G zależy od układu pamięci. Decyzja (zmieniona): wstawki wykonuje emulator procesora ZAM-41 na wspólnej pamięci słów (`docs/interpreter.md` §3.7). Kodu zdań SAKO nie emulujemy, więc adresy kodu i zmiennych prostych są umowne (zmienne proste kopiowane do stałych miejsc na czas wstawki). Rozstrzygnięcie: pełny kompilator SAKO→SAS (M9).

**10.5. Wektory błędów zmiennoprzecinkowych (słowa 4 i 5) w programie SAKO** — P2
KO 231 podaje stan początkowy `STO 504`/`STO 505` dla gołego SO. Program SAKO zgłasza nadmiar jako `ZN`/`ZP`/`ZZ` [G 390] i zna `NIWELUJ NADMIARY`, więc jego system wykonania musiał mieć własną obsługę pod słowami 4 i 5 [wniosek]. Decyzja: `SAS_FLOAT_TRAPS_SAKO = true`, błąd zmiennoprzecinkowy we wstawce zgłasza się tak samo jak w wyrażeniu SAKO; `false` = `STO 504`/`STO 505`. Linki: `zam-41/rozkazy.md` §5.2, §7.1.

**10.6. Wskaźnik nadmiaru SAKO a wskaźnik N maszyny** — P3
`GDY BYL NADMIAR` [05] bada wskaźnik, który na maszynie jest najpewniej rejestrem N (`PZN` „przeskocz przy zerze nadmiaru”) [wniosek]. Decyzja: `SAS_SHARES_OVERFLOW = true`, N na wejściu do wstawki = wskaźnik SAKO, po wyjściu odwrotnie. Rozstrzygnięcie: kod translatora SAKO (poza korpusem).

**10.7. Etykieta na końcu wstawki; skok poza wstawkę** — P3
G wymaga etykiet przed instrukcjami [G 339], ale nie zabrania etykiety przed `JEZYK SAKO`; na maszynie wskazywałaby kod następnego zdania. Decyzja: dozwolona, skok na nią kończy wstawkę. Sterowanie może opuścić pole wstawki tylko (1) na jej koniec (pierwsze słowo za nią, także skok na taką etykietę) i (2) we wstawce w podprogramie pod bieżący adres powrotu, czyli adres, pod który prowadzi `WRO F'` w chwili wejścia do wstawki, obojętnie jaką drogą program tam trafi (`WRO F'`, `WRO` przez kopię `F'`, `SKO` pod wyliczony adres). Każdy inny cel poza polem to błąd wykonania, bo kodu zdań SAKO nie emulujemy: słowa 0–3, 12–15, 32–855 (także 35) to „wejście do systemu operacyjnego”, adresy zastępcze funkcji „wywołanie funkcji SAKO z wstawki nieobsługiwane”, adresy od 856 „skok poza wstawkę SAS”; słowa wektorów (4–11, 16–31) działają jak w SO. Tę samą regułę stosuje interpreter i kompilator (pętla gospodarza).

**10.8. Ramka podprogramu z wstawką: powrót, adresy funkcji, typy** — P3
Układ ramki jest z G 354–355 (13 §5). Uzupełnienia `[wniosek]`: `F'` zawiera ULR z adresem powrotu (w interpreterze stałą `SAS_RETURN` = 32767 poza obszarem SO i polami wstawek, w kompilacie prawdziwy ULR wywołania), a powrót następuje przy skoku pod adres z `F'` z chwili wejścia do wstawki, więc `WRO` przez `F'` działa jak `WROC`; słowo 35 nie ma szczególnego znaczenia; funkcje podstawione przez nazwę dostają adresy zastępcze (po dwa słowa), których wykonanie jest błędem, bo wołania funkcji SAKO z wstawki nie emulujemy; funkcja napisana w SAS (podprogram bez listy wyników) zwraca wartość z A albo A,M [G 356]. Tryb ścisły typów (`STRICT_TYPES`) nie sprawdza bloków formalnych z listy `JEZYK SAS`, bo wstawka typu nie uwzględnia [G 349]; przykład G 356 podstawia blok całkowity za formalny ułamkowy. Rozstrzygnięcie: kod translatora SAKO (poza korpusem).

**10.9. Makrorozkazy funkcji elementarnych we wstawkach (`SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN`)** — P3
Biblioteka makrorozwinięć (G Część III) jest poza korpusem, a G 357–358 podaje tylko listy parametrów. Decyzje `[wniosek]`: (1) makro liczy gospodarz tymi samymi funkcjami co SAKO (G 338: jeden podprogram biblioteczny), nie kodem maszynowym; asembler daje znacznik (`OWW` z numerem makra) i po jednym słowie na parametr, więc rozwinięcie ma `1 + n` słów (długość oryginału nieznana; `* + n` obok makra, SAS41 14, liczy się inaczej); słowo znacznika zmienione przez kod daje zwykły błąd 512. (2) Argument to adres z `+` i `*`, liczony w czasie wykonania jak adres efektywny rozkazu; `*` w argumencie to błąd 47 (G 354). (3) `ARG`, `WYNIK` ułamkowe (2 słowa); `K`, `N` to adresy słów całkowitych (G 357); nieznane `K` i `N < 1` to błąd wykonania. (4) `Q` = adres skoku przy błędzie dziedziny (`LN`, `AC`, `TG`, `AR`; także pierwiastek parzysty z ujemnej w `PKS`/`PWN`): LR := `Q`, `WYNIK` bez zmian; bez `Q` błąd jak ta sama funkcja SAKO (kody H, `NIWELUJ NADMIARY`). (5) Brakujące funkcje: `ctg = COS/SIN` (błąd `TG` przy `SIN = 0`), `2^x = exp(x·ln 2)`, pierwiastek n-tego stopnia `exp(ln|x|/n)` (n = 2, 3 jak `PWK`, `PWS`), zaokrąglenie do najbliższej. (6) Za mało argumentów: 50, za dużo: 47. Rozstrzygnięcie: Część III „Biblioteka” (kody błędów i dokładność makr oryginału).

---

## 11. Maszyna ZAM-41 i emulator

**11.1. OWW: brak opisów działania NAS, PZS, PRP… i rejestrów kanału** — P3
Linki: `zam-41/rozkazy.md` pyt. 1, `zam-41/architektura.md` pyt. 11. Decyzja: model przesłań SDY (czytnik, drukarka, TM, bęben) wystarcza interpreterowi SAKO.

**11.2. Liczba poziomów adresowania pośredniego: 6 czy 7; bit 3 słowa pośredniego; ujemne `ad` / `ad ≥ 2^18`** — P3 (dla interpretera SAKO) / P1 (dla emulatora)
Linki: `architektura#1–3`. Rozstrzygnięcie: KO 34–37, 69 (rys. 11), GZA 108.

**11.3. Blokady D i G (zakres `[128D,128G)` czy `[128D,128(D+G))`), przerwania i adresy wektorów (40, 41, 46)** — P3
Linki: `architektura#4–6`. `[sprzeczność]` KO vs GZA.

**11.4. Rozkazy programowane Pkl (P06–P31 vs 16 rozkazów, kod 16 ≤ kl), P12–P15, zapisy `LR+2`** — P3
Linki: `rozkazy#2–4`, `rozkazy#6`. Rozstrzygnięcie: „MASZYNA UŻYTKOWA”, SAS41.

**11.5. `SDY inicjuj` dla TM i bębna, numeracja urządzeń TM (KO 172 vs JL 39), czasy rozkazów, SOB z B=−0, zegar do AM** — P3
Linki: `rozkazy#5`, `rozkazy#7`, `rozkazy#10–12`, `architektura#7–8`, `architektura#10`.

**11.6. Podprogramowa vs sprzętowa realizacja DOZ/ODZ/MNZ/DZZ (KO vs GZA)** — P2
Link: `architektura#12`. Decyzja: semantyka z KO (wpływa na zaokrąglanie, pkt 1.1).

---

## 12. Historia

**12.1. Rok pierwszego translatora SAKO (1960/61/62); daty i parametry XYZ, ZAM-2 (12 sztuk vs 2 w ELWRO), ZAM-21, ZAM-41 (rok, tranzystory, pamięć 32 K vs 256 K); ZAM-3/„ZAM 4”** — P3
Link: `historia#1–7`. Rozstrzygnięcie: źródła zewnętrzne (patrz niżej).

**12.2. Pochodzenie raportu CIA, SAKOBOL, nazwisko autora (Mazurkiewicz vs „Kazurkiewicz”)** — P3
Link: `historia#8–10`.

---

## Czego szukać w internecie/archiwach

Dokumenty, które rozstrzygnęłyby najwięcej pytań P1/P2:

1. **„ZAM-41. Oprogramowanie, Część III — Biblioteka”** (Instytut Maszyn Matematycznych/Zakład Aparatów Matematycznych PAN/Warszawa) — implementacje `SIN`, `ARC`, `PWK`, `ENT`, `MOD`, `DOD`/`DZD` (pyt. 1.1, 1.4, 2.4, 1.12, 10.3).
2. **„ZAM-41. Opis maszyny / Maszyna użytkowa”** (Kompendium ZAM-41, rozkazy, jednostka arytmetyczna) — tryb zaokrąglania mantysy, zachowanie przy nadmiarze, zero zmiennoprzecinkowe, OWW (1.1, 1.2, 1.6, 1.7, 11.x).
3. **Pełne wydruki programów SAKO z ZAM-41** (instrukcje obsługi, zbiory zadań, prace dyplomowe, biblioteki programów z lat 1964–1970) z wydrukiem wyników zawierających: ujemne połówki w `I = …`, `ENT(−x)`, wyrażenia typu `-a-b`, `A◊B/C◊D`, dzielenie przez zero, nadmiar całkowity — pozwoliłyby zweryfikować 1.2–1.5, 2.1–2.3.
4. **Instrukcje systemu SO-141 / BCS(A), BCP(Q)** (opis programu sterującego, JOM, `OGRANICZ`, lista komunikatów translacji, grupy błędów, zakończenie bez `STOP`) — 3.1, 8.1–8.3.
5. **Skany G (Gliwice) w lepszej jakości** lub ich oryginalne kopie (wydruki Dodatków G, H, L; strony 112, 114, 123, 127, 295, 356) — rozstrzygają błędy druku 4.2–4.4, 9.4, 10.2.
6. **Dokumentacja translatora SAKO ZAM-41** (artykuły: Mazurkiewicz, Swianiewicz, Łukaszewicz, Majerski; „Informatyka” 1960s; materiały ze zbiorów Muzeum Informatyki, Archiwum PAN, ELWRO) — 2.1, 2.2 (priorytety), 3.1, 5.1.
7. **Biblioteki: Polona, Cyfrowa Biblioteka Narodowa, Archiwum PAN, repozytoria IMM/ICM, Muzeum Historii Komputerów (Warszawa)** — hasła „SAKO”, „ZAM-41”, „ZAM 41 oprogramowanie”, „Mazurkiewicz SAKO”, „Kompendium ZAM-41”.
8. **Żywi świadkowie / wspomnienia** (Turski, Łukaszewicz, Mazurkiewicz) — kolejność obliczeń, edycje translatora, SAKOBOL (12.x).
9. **Historia ZAM-2/ZAM-21/ZAM-41 (daty, liczba egzemplarzy, parametry)** — źródła wtórne i rocznikowe (Roczniki IMM, GZA, IW65) — 12.1.
10. **Dla ZAM-2 (tylko jeśli wpływa na ZAM-41):** pełny W2 rozdz. 5 (PDF 156–171) i C1 rozdz. 4; opis maszyny XYZ/ZAM-2 (rozstrzygnięcie zachowania nadmiaru, zera ze znakiem).
