# ZAM-41: lista rozkazów, SDY i rozkazy zmiennoprzecinkowe

Rozdział zawiera pełną listę rozkazów maszyny ZAM-41 dostępnych w programie użytkowym, rozkazy nielegalne, wywołania systemu (SDY), rozkazy zmiennoprzecinkowe i porównanie z listą rozkazów dopuszczalnych we wstawkach SAS. Organizację maszyny, rejestry i adresowanie opisuje [architektura.md](architektura.md).

**Źródła.** Główne: **KO** (Kompendium, 3.4: PDF 70–115; 3.5: PDF 116; 7.10–7.12: PDF 226–233). Porównanie: **G** (Dodatek E, PDF 335–337). Notacja parametrów: **SAS41** (PDF 11). Przykłady: **JL**. Dialekt: **ZAM-41**. Pewność: `[pewne]`, `[jedno źródło]`, `[wniosek]`, `[sprzeczność]`. Gdzie nie podano inaczej, opisy i kody pochodzą z KO i są jednym źródłem (druk jest czytelny, więc oznaczam je `[pewne]`, jeśli potwierdza je tablica 7.10 lub G Dodatek E).

---

## 1. Konwencje opisu

### 1.1. Symbolika [KO 70–73]

- Duże litery A, M, B, PAO(x) = **ciąg bitów** (bit 0 jest najstarszą cyfrą 2^23); małe a, m, b, pao(x) = **liczba ze znakiem** (bit 0 = znak, 1–23 = moduł); am = 47-bitowa liczba z A_1–23 i M_1–23, znak z A_0. AM jako zmiennoprzecinkowa: `am_z = am_u · 2^am_w` [KO 70–72] `[pewne]`.
- **x** = adres efektywny rozkazu lub jego parametr ([architektura.md](architektura.md) §4). Indeksy dolne oznaczają zakres bitów (`A_1-23`).
- `'` oznacza przeniesienie: `A'=1`, gdy wynik przekroczył zakres A; `m'` = +1/−1/0; `B'`, `PAO'`. Wynik poza zakresem jest obcinany od strony najstarszych bitów.
- `N := N ∨ …`: nadmiar jest **kumulowany** (zeruje go tylko PZN i przerwanie). ROB = rejestr roboczy. `∨ ∧ ⊕` = suma, iloczyn i różnica symetryczna bitów. E(y) = część całkowita; dla ujemnych „najmniejsza liczba całkowita nie mniejsza od y” (obcięcie ku zeru).
- Opis podaje **tylko te rejestry, które się zmieniają**; kolejne przypisania w jednym rozkazie wykonuje się po kolei (`A:=B, M:=A` używa nowego A) [KO 73].

### 1.2. Licznik rozkazów

„LR := LR+k” liczy się od adresu **bieżącego** rozkazu. Rozkaz sterujący sam ustala nowy LR; inne zwiększają LR o 1 [KO 68]. Skoki warunkowe przeskakujące kolejny rozkaz używają LR+2 (lub +3, +4, +5) [KO 75–86] `[pewne]`.

### 1.3. Znak zera [KO 116]

Po **DOA/DOB/DOM** zerowy wynik ma **znak liczby pobranej z pamięci**; po **ODA/ODB/ODM** znak **przeciwny** do znaku liczby z pamięci. Stąd `(+X)+(−X) = −0`, `(−X)+(+X) = +0`, `(+X)−(+X) = −0`, `(−X)−(−X) = +0`; `(+0)+(+0)=+0`, `(+0)+(−0)=−0`, `(+0)−(+0)=−0`, `(+0)−(−0)=+0`, `(−0)+(+0)=+0`, `(−0)+(−0)=−0`, `(−0)−(+0)=−0`, `(−0)−(−0)=+0` `[pewne]`. Reguła dotyczy dodawania w pamięci/rejestrze, nie ogólnej arytmetyki.

---

## 2. Rozkazy typu „a” (kod 6-bitowy, argument 15-bitowy)

Kody: dziesiętnie/ósemkowo wg tablicy 7.10.1 [KO 226] `[pewne]`. Kolumna „Zmienia” wskazuje rejestry i wskaźniki. „Legalne” oznacza dostępne w programie użytkowym przy F=0. Opis działania jest skrótem opisu KO 75–86; formuły KO podano wiernie, uproszczono jedynie zapis.

| Mnem. | Kod | Działanie | Zmienia |
|---|---|---|---|
| **SKO** | 0 / 00 | skocz: `LR:=x` | LR |
| **SDY** | 1 / 01 | skocz do dyrygenta (SO), zob. §4: `PAO(0):=ULR, F:=1, LR:=41` | PAO(0), F, LR |
| **SSL** | 2 / 02 | skocz ze śladem: `PAO(x):=ULR, LR:=x+1` | PAO(x), LR |
| **WRO** | 3 / 03 | wróć: `N:=N∨PAO_5(x), LR:=PAO_9-23(x)+1` | N, LR |
| **DOP** | 4 / 04 | dodaj do pamięci: `\|pao(x)\|:=\|pao(x)\|+1, N:=N∨PAO'(x), LR+1` (znak PAO_0 bez zmian) | PAO(x), N |
| **ODP** | 5 / 05 | odejmij od pamięci: a) pao(x)=0: `LR+1`; b) pao(x)≠0: `\|pao(x)\|:=\|pao(x)\|−1, LR+2` (znak bez zmian) | PAO(x), LR |
| **P06–P11** | 6–11 / 06–13 | rozkazy programowane (§6) | wg §6 |
| **DOZ** | 12 / 14 | dodaj w zmiennym przecinku (§5) | AM, LR |
| **ODZ** | 13 / 15 | odejmij w zmiennym przecinku (§5) | AM, LR |
| **MNZ** | 14 / 16 | mnóż w zmiennym przecinku (§5) | AM, LR |
| **DZZ** | 15 / 17 | dziel w zmiennym przecinku (§5) | AM, LR |
| **P16–P31** | 16–31 / 20–37 | rozkazy programowane (§6); P31 = symboliczne we/wy | wg §6 |
| **PZA** | 32 / 40 | pamiętaj i zeruj A: `PAO(x):=A, A:=0, LR+1` | PAO(x), A |
| **PAM** | 33 / 41 | pamiętaj A i M: `PAO(x):=A, PAO(x+1):=M` | PAO(x), PAO(x+1) |
| **PAD** | 34 / 42 | jak PAM; modyfikacja B **podwójna** (2b) | j.w. |
| **UAD** | 35 / 43 | umieść w A i M długo: `A:=PAO(x), M:=PAO(x+1)`; modyfikacja B podwójna | A, M |
| **UAM** | 36 / 44 | umieść w A i M: `A:=PAO(x), M:=PAO(x+1)` | A, M |
| **UMA** | 37 / 45 | `A:=PAO(x)` | A |
| **DOA** | 38 / 46 | `a:=a+pao(x), N:=N∨A'` (znak zera §1.3) | A, N |
| **ODA** | 39 / 47 | `a:=a−pao(x), N:=N∨A'` | A, N |
| **DOM** | 40 / 50 | `m:=m+pao(x), a:=a+m', N:=N∨A'` (m' z przeniesieniem ze znakiem) | M, A, N |
| **ODM** | 41 / 51 | `m:=m−pao(x), a:=a−m', N:=N∨A'` | M, A, N |
| **MNM** | 42 / 52 | mnóż mnożnik: `am:=m·pao(x), A_0:=M_0⊕PAO_0(x), M_0:=A_0` (znak iloczynu do A_0 i M_0) | A, M |
| **DZD** | 43 / 53 | dziel AM: a) `\|pao(x)\|>\|a\|`: `ROB:=AM, m:=E(am:pao(x)), M_0:=A_0⊕PAO_0(x), a:=rob−m·pao(x), A_0:=ROB_0, LR+2`; b) `\|pao(x)\|≤\|a\|`: `LR+1` (nadmiar dzielenia, bez zmiany rejestrów) | A, M, LR |
| **DOL** | 44 / 54 | `A:=A∨PAO(x)` | A |
| **OSL** | 45 / 55 | `A:=A⊕PAO(x)` | A |
| **MNL** | 46 / 56 | `A:=A∧PAO(x)` | A |
| **POL** | 47 / 57 | porównaj logicznie (jako ciągi bitów A i PAO, nie a/pao): A<PAO(x) `LR+1`; A>PAO(x) `LR+2`; A=PAO(x) `LR+3` | LR |
| **ZZR** | 48 / 60 | grupa rozkazów z 6-bitowym rozszerzeniem i 8-bitowym parametrem (§3) | — |
| **PMM** | 49 / 61 | `PAO(x):=M` | PAO(x) |
| **UMM** | 50 / 62 | `M:=PAO(x)` | M |
| **PMB** | 51 / 63 | `PAO(x):=B` | PAO(x) |
| **UMB** | 52 / 64 | `B:=PAO(x)` | B |
| **POB** | 53 / 65 | porównaj B (jako liczby b i pao): a) `b<pao(x)` lub `b=−0, pao=+0`: `LR+1`; b) `b>pao(x)` lub `b=+0, pao=−0`: `LR+2`; c) `b=pao(x)≠0` lub `b=pao=−0` lub `b=pao=+0`: `LR+3` | LR |
| **DOB** | 54 / 66 | `b:=b+pao(x), N:=N∨B'` (znak zera §1.3) | B, N |
| **ODB** | 55 / 67 | `b:=b−pao(x), N:=N∨B'` | B, N |
| **SUB** | 56 / 70 | skocz i umieść w B: `B:=PAO(2), LR:=x` | B, LR |
| **SOB** | 57 / 71 | skocz odejmując od B: a) b=0: `LR+1`; b) b≠0: `B:=B−1, LR:=x` (operuje na B jako ciągu bitów) | B, LR |
| **SLR** | 58 / 72 | skocz pamiętając ULR: `PAO(1):=ULR, LR:=x` | PAO(1), LR |
| **SSE** | 59 / 73 | skocz do segmentu: `LR:=x+B_6-15, B_6-15:=0` (B_6-15 ≤ 1023) | LR, B |
| **SMA** | 60 / 74 | skocz przy minusie A: A_0=1 → `LR:=x`; A_0=0 → `LR+1` | LR |
| **SZA** | 61 / 75 | skocz przy zerze A: a=0 (+0 lub −0) → `LR:=x`; a≠0 → `LR+1` | LR |
| **UEB** | 62 / 76 | umieść adres efektywny w B: `B:=x, LR+1` | B |
| **OWW** | 63 / 77 | operacje we/wy (nielegalne, §3.3) | — |

Uwagi:
- **KOD 48 i 63** nie występują w druku tablicy 7.10.1 (brak wiersza „48/60” i „63/77”); wartości wynikają z opisu ZZR (48) i OWW (63) w KO 61 i 87 `[pewne]`.
- **Kolejność B przy adresowaniu**: rozkazy DOZ, ODZ, MNZ, DZZ, UAD, PAD dodają **2b**, pozostałe **b** (KO 69, rys. 11; tabela: „modyfikacja B-rejestrem — podwójna”) `[pewne]`.
- Rozkazy SOB i SSE używają B bez uwzględnienia znaku w sposób opisany wprost; nie wiadomo, jak SOB traktuje −0 (zob. §9).
- PEB i PRB (ZZR) porównują B z parametrem 8-bitowym, nie z pamięcią.

---

## 3. Rozkazy ZZR (KOD 48), OWW (KOD 63) i rozkazy nielegalne

### 3.1. Rozszerzenia ZZR (tablica 7.10.2) i rozkazy legalne

Pole: `(KOD=48)·2^15 + ROZSZ·2^9 + PAR`; ROZSZ dziesiętnie/ósemkowo wg KO 227 `[pewne]`; wartości **parzyste** i niewymienione to **NNR** [KO 227]. x = parametr 8-bitowy (bity 16–23 po modyfikacjach) [KO 61, 70]. Oznaczenie *(N)* = nielegalny.

| Mnem. | ROZSZ dz/okt | Działanie | Zmienia |
|---|---|---|---|
| **PEB** | 1 / 01 | przeskocz przy większym od B: `\|b\|>x` → `LR+1`; `\|b\|≤x` → `LR+2` (x ≤ 255) | LR |
| **PPB** | 3 / 03 | przeskocz przy plusie B: B_0=0 → `LR+2`; B_0=1 → `LR+1` | LR |
| **PZN** | 5 / 05 | przeskocz przy zerze nadmiaru: N=0 → `LR+2`; N=1 → `N:=0, LR+1` | N, LR |
| **LMB** | 7 / 07 | mnóż logicznie M i prześlij do B: `B:=M∧x` (x ≤ 255) | B |
| **PDG** *(N)* | 9 / 11 | pisz w D i G: `G:=A_6-16, D:=M_6-16` | G, D |
| **NZB** | 11 / 13 | neguj znak B: `B_0:=1−B_0` | B |
| **PLA** *(N)* | 13 / 15 | pisz lampki: `L:=A_16-23` | L |
| **CKA** | 15 / 17 | czytaj klucze do A (24 klucze stolika) | A |
| **LCD** | 17 / 21 | AM w lewo cyklicznie x razy (x ≤ 63): `ROB_0:=A_0; A_0-22:=A_1-23; A_23:=M_0; M_0-22:=M_1-23; M_23:=ROB_0` | A, M |
| **PCD** | 19 / 23 | AM w prawo cyklicznie x razy: `ROB_23:=M_23; M_1-23:=M_0-22; M_0:=A_23; A_1-23:=A_0-22; A_0:=ROB_23` | A, M |
| **LAR** | 21 / 25 | AM w lewo arytmetycznie: `am:=am·2^x, N:=N∨A', A_0:=M_0` (x ≤ 63) | A, M, N |
| **PAR** | 23 / 27 | AM w prawo arytmetycznie: a) 46≤x≤63: `a:=+0, m:=+0`; b) x<46: `am:=am:2^x, M_0:=A_0` | A, M |
| **LCA** | 25 / 31 | A w lewo cyklicznie x razy (x ≤ 63): `ROB_0:=A_0; A_0-22:=A_1-23; A_23:=ROB_0` | A |
| **PCA** | 27 / 33 | A w prawo cyklicznie x razy: `ROB_23:=A_23; A_1-23:=A_0-22; A_0:=ROB_23` | A |
| **LCM** | 29 / 35 | M w lewo cyklicznie x razy | M |
| **PCM** | 31 / 37 | M w prawo cyklicznie x razy | M |
| **STO** *(N)* | 33 / 41 | stop; parametr 9-bitowy x ≤ 511 (bity 15–23, bez modyfikacji); przy F=1 `LR+1` i stop maszyny; przy F=0 SO kończy program z przyczyną x | LR |
| **PPM** | 35 / 43 | przeskocz przy plusie M: M_0=0 → `LR+2`; M_0=1 → `LR+1` | LR |
| **PRM** | 37 / 45 | przeskocz przy różnym od zera M: m=0 → `LR+1`; m≠0 → `LR+2` | LR |
| **WBM** | 39 / 47 | wykładnik z B do M: `M_0:=B_0, M_16-23:=B_16-23` | M |
| **WMB** | 41 / 51 | wykładnik z M do B: `B_0:=M_0, B_1-15:=0, B_16-23:=M_16-23, M_0:=A_0, M_16-23:=0` | B, M |
| **ZMB** | 43 / 53 | zamień M z B: `ROB:=M, M:=B, B:=ROB` | M, B |
| **PRB** | 45 / 55 | przeskocz przy różnym B: `B=x` (cały rejestr, nie b) → `LR+1`; `B≠x` → `LR+2` (x ≤ 255) | LR |
| **NNR** | 47, 61, 63 i inne parzyste / 57, 75, 77 | nic nie rób (także rozszerzenia parzyste) | LR |
| **NOR** | 49 / 61 | normalizuj (zob. §5.4) | A, M, B, N, LR |
| **OKZ** | 51 / 63 | zaokrąglij w zmiennym przecinku (zob. §5.4) | A, M, B |
| **OAM** | 53 / 65 | zaokrąglij A i M: `M_23:=1; jeśli M_1=1: A_1-23:=A_1-23+1, N:=N∨A'` | A, M, N |
| **ZZN** | 55 / 67 | zrównaj znaki: `am:=a·2^23+m`; jeśli am=0: `A_0:=0, M_0:=0` | A, M |
| **ZBA** | 57 / 71 | zamień B z A: `ROB:=B, B:=A, A:=ROB` | A, B |
| **ZAM** | 59 / 73 | zamień A z M | A, M |

Przy wszystkich: `LR+1`, o ile nie podano inaczej. Przesunięcia „x razy” wykonują się po `LR:=LR+1` [KO 79–81] `[pewne]`.

### 3.2. Zależności (częste pułapki)

- `LAR`, `PAR`, `NOR`, `OKZ`: znak AM trzymany w A_0, w M_0 jest kopią (A_0:=M_0 po przesunięciu w lewo, M_0:=A_0 po przesunięciu w prawo) `[pewne]`.
- `PAR` z x = 46…63 zeruje A i M z **dodatnim** znakiem; z x < 46 przesuwa am (znak z A_0) `[pewne]`.
- `ZZN` składa `a·2^23 + m` w 47-bitowy am (bity A_1–23 na starsze) — służy do „dopisania” znaku w mnożeniu/dzieleniu `[wniosek]`.

### 3.3. Rozkazy nielegalne (3.4.3) [KO 86–88] `[pewne]`

Opis dotyczy F=1 (przy F=0: ULR do słowa 0, F:=1, skok do 40; [architektura.md](architektura.md) §6.2). D, G i L to rejestry 11-, 11- i 8-bitowe.

| Mnem. | Kod | Działanie |
|---|---|---|
| **PDG** | 48/9 | `G:=A_6-16, D:=M_6-16` |
| **PLA** | 48/13 | `L:=A_16-23` |
| **STO** | 48/33 | `LR+1`, zatrzymaj maszynę; przy F=0: zakończenie programu z przyczyną x (≤ 511) |
| **OWW** | 63 | grupa 16 rozkazów: współpraca z urządzeniami przez kanał (8) lub arytmometr (8) |

**OWW (tablica 7.10.3)**, ROZSZ dz/okt; lewa kolumna kanału, prawa arytmometru; **wszystkie nielegalne** [KO 227]:

| ROZSZ | kanał | arytmometr |
|---|---|---|
| 0 | NAS nadaj sygnał | NAS nadaj sygnał |
| 1 | PZS przeskocz przy zerze sygnału | PZS |
| 2 | PRP pisz równolegle z pamięci | PRA pisz równolegle z akumulatora |
| 3 | CRP czytaj równolegle do pamięci | CRA czytaj równolegle do akumulatora |
| 4 | PTB pisz po trzy znaki blok słów | PTA pisz trzy znaki z akumulatora |
| 5 | CTB czytaj po trzy znaki blok słów | CTA czytaj trzy znaki do akumulatora |
| 6 | PBP pisz równolegle blok słów | NNR |
| 7 | CBP czytaj równolegle blok słów | NNR |

W KO każdy z nich jest opisany tylko jako „Operacja OWW (kanał/arytmometr)”; **bez opisu działania** (zob. §9) [KO 86–88]. NAS i PZS dotyczą kanału i arytmometru jednocześnie.

---

## 4. Wywołania systemu: rozkazy SDY (3.4.4–3.4.5)

SDY (kod 1) wchodzi do systemu operacyjnego (SO-141). Działanie sprzętowe: `PAO(0):=ULR, F:=1, LR:=41`; parametr (15 bitów) czyta SO [KO 88–89] `[pewne]`. Parametr dzieli się na 4 grupy: **L** (legalne, dla wszystkich programów), **T** (T-legalne: translatory, nie programy użytkowe), **N** (nielegalne, tylko SO), inne (bez znaczenia) [KO 89]. Po SDY mogą następować **słowa danych** (łączniki); „LR+k” w opisach liczy je. Pełny opis wywołań jest w innej publikacji IMM („ZAM 41 Oprogramowanie (System 141), cz. I”) [KO 91], której nie mamy.

### 4.1. Numery i symbole urządzeń (6.1) [KO 171–173] `[pewne]`

Symbole: CP czytnik taśmy papierowej, DP perforator, DW drukarka wierszowa, BBS bęben systemu, BBM bęben podstawowy (użytkownika), TM taśma magnetyczna, CK czytnik kart; kolejne egzemplarze mają litery A, B, … (CPA, CPB, TMA…). Numer **uz** (do 7 bitów) osobno do pisania i czytania:

| symbol | uz pisanie | uz czytanie | stare |
|---|---|---|---|
| CPA | — | 1 | CTP1 |
| CPB | — | 3 | CTP2 |
| DPA | 0 | — | PTP1 |
| DPB | 2 | — | PTP2 |
| DWA | 4 | — | DW |
| BBS | — | 5 | BEBS |
| BBM | 6 | 7 | BEBP, BEBC |
| TMA | 8 | 9 | TP11/TC11 |
| TMB | 10 | 11 | TP12/TC12 |
| TMC | 12 | 13 | TP13/TC13 |
| TMD | 14 | 15 | TP21/TC21 |
| TME | 16 | 17 | TP22/TC22 |
| TMF | 18 | 19 | TP23/TC23 |
| CKA | — | 21 | CK |

Numeracja zgodna z JL (TM: czytanie 8, 10, 12…; pisanie 9, 11, 13… — **w JL kolumny „czytanie/pisanie” są przeciwne niż w KO**: JL 39 daje „czytanie 8, pisanie 9” dla TMA, KO 172 „pisanie 8, czytanie 9”) `[sprzeczność]`. Numery innych urządzeń mogą zależeć od edycji SO. Urządzenia specjalne mają numer **us**: TMS 0 (pis.)/1 (czyt.), BBS 4/5, BBM 6/7 [KO 173].

### 4.2. Kodowanie parametru i rejestry ZX

Notacja `a/k` = `a·2^(23−k)` (SAS41 11; zob. [architektura.md](architektura.md) §3.4). Pole **np** (numer przesłania) ma 6 bitów (bity 18–23; używane 0–31, zalecane 31, 30, …, bo 0, 1, … zajmuje symboliczne we/wy) [KO 125]. Pole **uz/tm/sw/ua/us** zajmuje bity do 17 włącznie; rodzajowe podkody `g/o` (np. `3/20+6`) to 6-bitowa liczba `8g+o` na bitach 18–23. Układ pól to **[wniosek]** z zapisu; wartość „ósemkowa bazowa” w tabeli to parametr przy wszystkich polach zmiennych = 0 (policzone programem z wyrażeń KO 88–91).

**ZX(np)** — rejestr warunków przesłania np (7 bitów); suma flag: **2** zbliżający się koniec TM, **4** przesłanie błędne, **8** puste, **16** niepełne, **32** nadmiar, **64** zakończono [KO 93] `[pewne]`.

### 4.3. Zestawienie wszystkich SDY (tabela parametrów KO 90–92)

Kolumny: wzór parametru wg KO; wartość bazowa (okt.); L/T/N; nazwa; skrót działania (LR = adres SDY; „+k” = adres powrotu; **dane** = słowa po SDY lub rejestry). **Pełny opis tylko dla L**; T i N tylko nazwa (KO nie opisuje ich w 3.4.5).

#### a) Przesłania [KO 93–96]

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `np` (0–31) | 0 | L | **Inicjuj przesłanie.** Zainicjuj wcześniej zdefiniowane przesłanie np (po zakończeniu poprzedniego i zwolnieniu urządzenia, nie dla CK): `ZX(np):=0`, po zakończeniu ustaw ZX(np). Dla bębna: po SDY słowo `1/3+abeb` (adres bębnowy), powrót `LR+2`; dla innych: `LR+1`. TM: koniec taśmy → `BTM:=BTM`; odłączona → `BTM:=−0`; inaczej `BTM:=BTM+1`. Dla us tylko bęben użytkownika |
| `1/10+uz/17+np` | 20000 | L | **Zdefiniuj przesłanie dla uz.** Dane: słowo `apao` (adres w PAO), słowo `n` (liczba słów). Zdefiniuj przesłanie n słów do/z uz; `LR+3` |
| `1/10+1/11+us/17+np` | 30000 | L | **Zdefiniuj przesłanie dla us** (bęben). j.w.; `LR+3`. W tabeli KO podpis „dla ua”, w opisie „dla us” `[sprzeczność]` drobna |
| `2/10+W/17+np` | 40000 | L | **Sprawdź warunek.** `ZX(np)∧W=0` → `LR+2`; inaczej `LR+1` (W = suma flag) |
| `3/10+W/17+np` | 60000 | L | **Czekaj i sprawdź warunek.** Jeśli przesłanie np niezdefiniowane → `LR+2`; inaczej czekaj na koniec, potem jak „sprawdź warunek” |
| `1/11+np/17+1/20+5` | 10015 | L | **Podaj definicję przesłania.** Dane: `apao`. Niezdefiniowane: `PAO(apao):=+0, LR+2`; zdefiniowane: `PAO(apao):=ZX(np)·2^17+1; PAO(apao+1):=uz lub 64+us; PAO(apao+2):=adres; PAO(apao+3):=ilość; LR+2` (w druku oba przypadki dają LR+2, zob. §9) |
| `1/11+np/17+7/20+4` | 10074 | L | **Rozdefiniuj przesłanie.** Jeśli przesłanie w toku → rozkaz nielegalny; inaczej definicja przestaje obowiązywać; `LR+1` |
| `1/11+uz/17+2/20+5` | 10025 | N | Zdefiniuj absolutnie przesłanie O dla urządzenia |

#### b) Urządzenia [KO 96–98]

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/17` | 100 | L | **Podaj uz do B.** Dane: `A_0-5=0, A_6-23=nazwa urządzenia w KW-6`. Brak → `B:=0, LR+1`; jest → `B:=uz·2^6, LR+2` |
| `1/17+1` | 101 | L | **Podaj opis urządzenia.** Dane: `apao`, `A_0-5=uz`. Brak → `PAO(apao+7):=nazwa działającego superwizora (KW-6, do prawej), LR+2`. Jest (nie bęben) → `PAO_8-23(apao):=symbol urządzenia w KW-8; PAO_16-23(apao+1):=nr kanału w KW-8 lub −0 (arytmometr); PAO_8-23(apao+2):=nr modułu w KW-8; PAO_0-14(apao+3):=nr kanału binarnie; PAO_15-23(apao+3):=nr modułu binarnie; PAO(apao+4):=1 DW1, 2 DW2, 4 DW2E (inne przypadkowe); PAO(apao+5):=liczba wierszy na stronie DW; PAO_6-23(apao+6):=nazwa w KW-6; PAO(apao+7):=nazwa superwizora; PAO(apao+8):=numer problemu; LR+3`. Bęben: `apao+1…+5` przypadkowe |
| `1/11+uz/17+3/20+7` | 10037 | L | **Zwolnij uz.** `LR+1` (nic) |

#### c) Taśmy magnetyczne [KO 98–105]

Taśma jest otwarta do czytania, do czytania-pisania lub zamknięta; na początku problemu wszystkie są otwarte; po zamknięciu trzeba otworzyć ponownie; przy końcu problemu otwarte i niezamknięte są zamykane automatycznie. Każdy z poniższych zwraca `BTM:=−0` (brak taśmy w zestawie) `LR+1`, jeśli „taśmy brak”.

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/11+tm/17+0/20+0` | 10000 | L | **Cofnij TM** o 1 blok: taśma odwinięta (BTM=0) → `LR+1`; inaczej `BTM:=BTM−1`, `LR+1` |
| `…+0/20+1` | 10001 | L | **Posuń TM** o 1 blok: przy końcu → `LR+1`; inaczej `BTM:=BTM+1` (nadmiar uz wypisany po problemie), `LR+1` |
| `…+0/20+2` | 10002 | L | **Odwiń TM**: odwinięta → `LR+1`; inaczej rozpocznij odwijanie, po nim `BTM:=0`, `LR+1` |
| `…+0/20+3` | 10003 | L | **Kasuj TM** (ok. 8 cm taśmy); przy końcu `LR+1`; `LR+1` |
| `…+0/20+4` | 10004 | L | **Czekaj na wolną TM** (taśma musi być otwarta): zawieś do końca operacji; `LR+1` |
| `…+0/20+5` | 10005 | L | **Zbadaj zajętość TM**: trwa operacja → `LR+1`; inaczej `LR+2` |
| `…+0/20+6` | 10006 | L | **Zbadaj niegotowość TM**: niegotowa → `LR+1`; inaczej `LR+2` |
| `…+0/20+7` | 10007 | L | **Zbadaj blokadę zapisu TM**: zablokowany → `LR+1`; inaczej `LR+2` |
| `1/11+tm/17+1/20+3` | 10013 | L | **Zapisz masyw na TM.** Dane: `apao`, `n`. Dziel n słów na bloki po 1024 (ostatni krótszy), dopisz metrykę (3.6), zapisz; `B:=nr pierwszego bloku, AM:=suma kontrolna`; koniec taśmy w trakcie → `LR+3`; inaczej `LR+4`. tm do pisania; rozdefiniowuje przesłanie O |
| `…+1/20+4` | 10014 | L | **Sprowadź masyw z TM.** Dane: `apao`, `n`, `m` (nr bloku). Czytaj n słów od bloku m, sprawdź sumy kontrolne i numery; błąd/koniec taśmy → `LR+5`; poprawnie → informacje bez metryk do PAO od apao, `LR+4`. tm do czytania; n pełne bloki |
| `…+3/20+0` | 10030 | L | **Ustaw TM na bloku B** (B=nr bloku): brak taśmy → `BTM:=−0`; `B≤0` → blok 0, `BTM:=0`; `B≥` ostatni → ostatni blok (nadmiar zapisany); inaczej `BTM:=B`; zawsze `LR+1` |
| `…+3/20+1` | 10031 | L | **Podaj BTM do B**: brak → `B:=−0`; inaczej `B:=BTM`; `LR+1` |
| `…+3/20+2` | 10032 | L | **Sprawdź otwarcie TM**: nieotwarta `LR+1`; do czytania `LR+2`; do czytania-pisania `LR+3` |
| `…+3/20+3` | 10033 | L | **Otwórz TM.** Dane: wskaźnik dostępu + `apao` (27 słów na metrykę). Brak taśmy: `B:=2, LR+3`. Zablokowana (zapis): odwiń, `BTM:=0`, otwórz do czytania, wypisz na monitorze `OTW TM M-K VOL 123456`, metryka do PAO, `LR+4`. Odblokowana: j.w. do czytania i pisania, `LR+5`. Szpule ogólnodostępne: wskaźnik dostępu = 64 |
| `…+3/20+5` | 10035 | L | **Zamknij pisanie na TM**: zamknij do pisania, o ile otwarta do pisania; dla urządzeń innych niż TM = NNR; `LR+1` |
| `…+3/20+6` | 10036 | L | **Zamknij TM.** Dane: `apao` — tekst KW-8 do 6 słów, ostatnie = 0. Nieotwarta → `LR+2`; inaczej odwiń, zamknij, wypisz `ZAM TM M-K VOL 123456` + tekst; `LR+2` |
| `1/11+tm/17+2/20+0` | 10020 | T | Załaduj BTM wg B |
| `…+2/20+2` | 10022 | T | Odwiń absolutnie TM |
| `…+2/20+4` | 10024 | T | Wpisz otwarcie urządzenia |
| `1/12+ua/17+3/20+0` | 04030 | N | Ustaw TMS na bloku B |
| `…+3/20+1` | 04031 | N | Podaj BTM TMS do B |
| `1/12+ua/17+2/20+0` | 04020 | N | Załaduj BTM ua wg B |
| `…+2/20+2` | 04022 | N | Odwiń absolutnie ua |
| `…+2/20+5` | 04025 | N | Zdefiniuj absolutnie przesłanie O dla ua |
| `1/12+ua/17+0/20+0` | 04000 | N | Cofnij ua |
| `…+0/20+1` | 04001 | N | Posuń ua |
| `…+0/20+2` | 04002 | N | Odwiń ua |

#### d) Symboliczne wejścia i wyjścia (SWW) [KO 105–106]

`sw` = numer symbolicznego wejścia **lub 16 + numer symbolicznego wyjścia**.

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/11+sw/17+1/20` | 10010 | L | **Dołącz SWW.** Dane: `PAO(38)` = adres dołączanego SWW. Sprowadź podprogram i dekoder od adresu PAO(38), przygotuj do pracy, `PAO(38):=PAO(38)+długość podprogramu+długość dekodera`, `LR+1`. Przekroczenie adresu z PAO(57) → przerwanie programu |
| `1/11+sw/17+1/20+1` | 10011 | L | **Odłącz SWW**, `LR+1` |
| `1/11+0/17+1/20+2` | 10012 | L | **Odłącz wszystkie SWW** oprócz wejścia i wyjścia nr 0; `LR+1` |

#### e) Monitor [KO 106–109]

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/17+5/20` | 150 | L | **Pisz na monitorze.** Dane: tekst do 100 znaków KW-8 po 3 w słowie (bity 0–7, 8–15, 16–23), zakończony NL; `B`=adres. Wypisz NL, numer priorytetu i tekst; `LR+1` |
| `1/17+5/20+1` | 151 | L | **Czytaj monitor.** `B`=adres pola. Wypisz NL i numer priorytetu, wczytaj znaki zdekodowane na KW-8 po 3 na słowo od `B`; `LR+1`. NL zaczyna wczytywanie od początku; `-` i `*` adjustują ostatnie słowo do prawej (wypełnienie NU), `*` dekodowany na NL i kończy; po 31 słowach dalsze znaki pomijane (ostatnie ≤2 znaki i NL w słowie 31); brak tekstu przez ok. 2 min → `PAO(B):=84` (`*` w KW-8) i dalej. Bufor 32 słowa |
| `1/11+0/17+7/20+2` | 10072 | L | **Pisz na monitorze z M-2.** Dane: `B`=adres tekstu ≤100 znaków w kodzie M-2, po 4 w słowie (znak 1 na bitach 1–5, znak 2 na 7–11 itd.; bity 0, 6, 12, 18 = 0), zakończony znakiem „pusty”. Czekaj na koniec poprzedniej operacji, wypisz; `LR+1` |

#### f) Biblioteka [KO 109–112]

Nazwy zbiorów w KW-6 SO adjustuje do lewej.

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/11+uz/17+7/20+1` | 10071 | L | **Wymień program.** Dane: `apao`, `n`, `abeb`, adres startu. Przesłanie 0 z/do bębna (uz = bęben) n słów od `abeb` do/z PAO od `apao`; wykonaj; `LR:=adres startu` |
| `1/17+7` | 107 | L | **Przeadresuj.** Dane: `apao`, `n`. Od każdego **ujemnego** słowa w sekwencji przeadresowywanej odejmij `apao`; `LR+3`. Sekwencja: zaczyna się w `apao` lub w słowie `+8388607`, kończy w `apao+n−1` lub w słowie `−8388607`, nie zawiera słowa `−8388607` [KO 109–110] |
| `1/17+1/20+1` | 111 | L | **Podaj zbiór.** Dane: nazwa zbioru KW-6. Jest zbiór zwarty w bibliotece i mieści się na bębnie → sprowadź zbiór na bęben, sekcję startową do PAO, `LR+3`; inaczej `LR+2` |
| `1/17+1/20+3` | 113 | L | **Przejdź do zbioru.** j.w. i wykonaj zbiór; inaczej nielegalny |
| `1/17+4` | 104 | L | **Podaj podzbiór legalnie.** Dane: nazwa zbioru, nazwa podzbioru. Jest i mieści się w PAO → sprowadź podzbiór, `LR+4`; inaczej `LR+3` |
| `1/17+6` | 106 | L | **Przejdź do podzbioru legalnie.** j.w. i wykonaj; inaczej nielegalny |
| `1/17+3` | 103 | L | **Wybierz z katalogu.** Dane: `A`=nazwa KW-6, `B=apao`. Jest zbiór → `PAO_0-11(apao):=min PAO (w 128 słowach); PAO_12-23(apao):=min bęben (w 128 słowach); PAO(apao+1):=długość metryki; PAO(apao+2):=adres biblioteczny metryki; LR+2`; brak → `LR+1` |
| `1/17+1/20` (110), `+2` (112), `+4` (114), `+5` (115), `+6` (116), `+7` (117) | — | T | Podaj metrykę do PAO; Podaj podzbiór; Przejdź do podzbioru; Ustaw na zbiorze; Ustaw na podzbiorze; Zapal legalność (kolejno) |
| `1/17+4/20+0` (140), `+1` (141) | — | T / N | Pisz metrykę do BM (T); Zwolnij bibliotekę (N) |
| `1/11+ua/17+7/20+0` | 10070 | N | Wymień program z przeadresowaniem |

#### g) Kalendarz i zegar [KO 113–114]

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/17+2` | 102 | L | **Podaj datę do A**: `A_0-8:=rok, A_9-23:=dzień roku`; `LR+1` |
| `1/17+5/20+4` | 154 | L | **Podaj datę kalendarzową do A**: `A_0-7:=dzień, A_8-15:=miesiąc, A_16-23:=rok`; `LR+1` |
| `1/17+5/20+3` | 153 | L | **Podaj godzinę do A**: `A_0-11:=godziny, A_12-17:=minuty, A_18-23:=sekundy`; `LR+1`; do 40 ms |
| `1/17+5/20+2` | 152 | L | **Podaj zegar do AM**: `A_1-23:=RZ_1-23, A_0:=0, M_1-6:=RZ_23-29, M_0:=0, M_7-23:=0`; `LR+1`; do 40 ms (RZ = rejestr zegara) |

#### h) Inne [KO 114–115]

| Parametr | okt. | L | Nazwa i działanie |
|---|---|---|---|
| `1/11+0/17+7/20+3` | 10073 | L | **Zawieś maszynę**: zawieś program do wprowadzenia startu z monitora (tekst: nr priorytetu − S*); `LR+1` |
| `1/17+5` (`1/17+0/20+5`) | 105 | L | **Podaj do B adres nazwy z A.** Dane: `apao`, `X` (szablon), `p` (krok), `n`. `p≤0` → `LR+5`. Inaczej porównuj A z `X∧PAO(apao)`, `X∧PAO(apao+p)`, …; równość → `B:=adres słowa, LR+6`; przekroczenie `apao+n−1` lub obszaru programu → `LR+5` |
| `1/17+5/20+6` | 156 | L | **Nadaj wartość T-etykiecie.** Dane: T-etykieta. Jest na liście lub są wolne miejsca → `T-etykieta:=A, LR+2`; inaczej nielegalny |
| `1/17+5/20+5` | 155 | L | **Podaj T-etykietę do A.** Dane: T-etykieta. Jest → `A:=T-etykieta, LR+3`; brak → `A:=liczba T-etykiet na liście, LR+2`; rozdefiniowuje przesłanie O |

*(Kolejność w „f)” przepisana z tabeli KO 90–92; „Przeadresuj” występuje w druku dwa razy z tym samym parametrem.)*

**Liczba wywołań SDY:** tabela KO 88–92 ma 67 różnych parametrów (46 L, 10 T, 11 N; policzone programem) oraz „Inicjuj przesłanie” (parametr `np`, L); wiersz „Przeadresuj” jest w druku zdublowany. Bit D rozkazu SDY służy do znakowania rozkazów do „przeadresowania” [KO 60].

### 4.4. Przykłady kodowania SDY (z JL i KO)

- `SDY 3/10+1/15+30` [JL 63]: `3·2^13 + 1·2^8 + 30 = 24862 = 060436` okt.; „czekaj i sprawdź warunek” z `W = 1/15 = 4·2^6`, czyli W=4 („przesłanie błędne”), np=30 `[pewne]` (zgodne z KO 90, 93).
- `SDY 1/10+30` [JL 63]: `2^13 + 30 = 8222`: „zdefiniuj przesłanie” (uz=0, np=30); po nim dwa słowa danych (`apao`, `n`) → powrót `LR+3` `[wniosek]`.
- Pełne słowo SDY: `KOD=1` ⇒ `(1<<15) | parametr` `[wniosek]`; np. SDY np=31: `0x8000+31`.

---

## 5. Rozkazy zmiennoprzecinkowe DOZ, ODZ, MNZ, DZZ i pokrewne

Dane: liczba w AM (A: znak ułamka i bity 1–23; M: bit 0 = znak wykładnika, bity 1–15 = reszta ułamka, bity 16–23 = |wykładnik|) oraz drugi argument w PAO(x), PAO(x+1) (liczba dwuwyrazowa; modyfikacja B **podwójna**). `am_z` = liczba w AM; `pao_z(x)` = liczba w PAO(x…); „znormalizowana”: `1/2 ≤ |u| < 1` lub `u=+0` i `w=−255` [KO 72] `[pewne]`. Opisy KO 76–78.

### 5.1. Działania

| Rozkaz | Warunek | Działanie |
|---|---|---|
| **DOZ** (12) | określony, gdy am_z i pao_z(x) znormalizowane **lub** pao_z(x) znormalizowane i ≠0 | `am_z := am_z + pao_z(x)`, wynik znormalizowany; `\|am_w\|>255` → `LR:=4`; inaczej `LR+1` |
| **ODZ** (13) | jak DOZ | `am_z := am_z − pao_z(x)`; jak wyżej |
| **MNZ** (14) | a) am_z i pao_z(x) znormalizowane | `am_z := am_z · pao_z(x)`; `\|am_w\|>255` → `LR:=4`; inaczej `LR+1` |
| | b) am_z **lub** pao_z(x) niezn. | `am_z := 0` (znormalizowane), `LR+1` |
| **DZZ** (15) | a) am_z i pao_z(x) znormalizowane, pao_z≠0 | `am_z := am_z : pao_z(x)`; `\|am_w\|>255` → `LR:=4`; inaczej `LR+1` |
| | b) am_z niezn., pao_z(x) znormalizowane i ≠0 | `am_z := 0`, `LR+1` |
| | c) pao_z(x) niezn. **lub** =0 | `LR:=5` (dzielenie przez zero / argument niezn.) |

### 5.2. Warunki błędów i wektory

- **Przekroczenie zakresu wykładnika** (`|am_w|>255`) → `LR:=4`, czyli skok do **słowa 4 programu** (adres w obszarze programu; D dodane jak do zwykłego adresu); domyślna zawartość PAO(4) to `STO 504` [KO 76–78, 231] `[pewne]`. Reguła `|am_w|>255` jest symetryczna (obejmuje też wykładnik poniżej −255), ale JL mówi o osobnym trybie „niweluj nadmiary”: **tak** zastępuje niedomiar (< 2^−256) zerem zmiennoprzecinkowym, **nie** sygnalizuje błąd wykonania [JL 49] `[sprzeczność]` opisu niedomiaru (zob. §9).
- **Dzielenie zmiennoprzecinkowe przez zero lub przez liczbę niezn.** → `LR:=5`; domyślnie PAO(5) = `STO 505` [KO 231] `[pewne]`.
- Programista może wpisać do słów 4 i 5 własny rozkaz (zwykle skok do obsługi błędu); wykonanie rozkazu typu DOZ… przez „Pkl” (§6) **nie** wykonuje skoków LR:=4/5 [KO 83] `[pewne]`.
- Niedomiar po prawej stronie normalizacji, zaokrąglanie, `OKZ` i błąd `b` (bez sygnalizacji nadmiaru): `OKZ` — „ewentualny nadmiar b nie jest sygnalizowany” [KO 78] `[pewne]`.

### 5.3. Wyniki zerowe i znaki

W MNZ b) i DZZ b) wynik to `+0` znormalizowane (u=+0, w=−255). Dla DOZ/ODZ wynik zerowy jest również zwracany w postaci znormalizowanej; znak zera nie jest podany (zob. §9).

### 5.4. NOR, OKZ i normalizacja

- **NOR** (48/49): a) `a=m=0`: `A_0:=M_0, LR+1`. b) `a≠0` lub `m≠0`: znajdź `rob`: `2^rob ≤ |am| < 2^(rob+1)`; `am:=am·2^(46−rob), A_0:=M_0, b:=b+(45−rob), N:=N∨B', LR+2`; jeśli `b=0` to `B_0:=1` (znak −0). Rozkaz normalizuje am (47 bitów) i **koryguje wykładnik w B** o liczbę przesunięć; używany po konwersji liczb całkowitych na zmiennoprzecinkowe [KO 78] `[pewne]` (a) i b) różnią się LR+1/LR+2 — przeskok następnego rozkazu po normalizacji). (uwaga: druk podaje `46−rob`, emulator przesuwa o `45−rob`; zob. §10 pkt 15)
- **OKZ** (48/51): `M_1-16:=M_1-16+1; A_1-23:=A_1-23+m'; LR+1`; jeśli `a=0` → `A_0:=M_0`; jeśli `A'=1` → `A_1:=1, A_2-23:=0, M_1-15:=0, b:=b+1` (jeśli `b=0` to `B_0:=0`) [KO 80] `[pewne]`.
- **WBM / WMB** (§3.1) przenoszą wykładnik między B i M.

---

## 6. Rozkazy programowane P06–P11, P16–P31

Rozkazy programowane (kody 6–11 i 16–31, tablica 7.10.1: KO 226) mają postać zwykłych rozkazów, ale ich wykonanie przekazuje sterowanie do podprogramu pod określonym adresem; KO opisuje działanie tak: „a) Jeśli w PAO(x) jest rozkaz programowany P_rs, to LR:=LR+1. b) Jeśli nie zachodzi przypadek a, to nie zmieniając LR pobierz i wykonaj rozkaz z PAO(x)” [KO 83] `[pewne]` (cytat), przy czym `x` oznacza prawdopodobnie numer rozkazu (słowo wejścia) `[wniosek]`. Wejścia w PAO programu [KO 231]:

| słowa PAO | znaczenie | stan początkowy |
|---|---|---|
| 6–11 | wejścia P06…P11 | 7.12.1 nie podaje stanu początkowego (słowa 6–15 „zmieniają się w sposób nieokreślony”); przyczyna 506 występuje przy nieustawionym słowie |
| 16–30 | wejścia P16…P30 | `STO 511` |
| 31 | wejście P31 (symboliczne wejście/wyjście) | `SSL 128` |

Przyczyna 506: „wykonanie jednego z rozkazów P06…P11 przy nieustawionej zawartości odpowiednio 6…11 słowa PAO”; 511: P16…P30 analogicznie [KO 228]. P31 obsługuje symboliczne we/wy przez rozdzielacz w słowach 128–191; przyczyny 507, 508, 510 [KO 228, 233].

W SAS rozkaz programowany definiuje się dyrektywą `PROD ⟨kod 16–30⟩, ⟨mnemonik⟩, ⟨arg formalny⟩ … KPRO`; argument formalny zastępuje się wyrażeniem adresowym z wywołania [SAS41 21–23, 27] `[pewne]`. Kody 12–15 zajmują DOZ…DZZ, więc P12–P15 nie istnieją [G 337 (raport)].

---

## 7. Zawartość wybranych słów PAO i przyczyny zakończenia

### 7.1. PAO 0–855 (SO) [KO 231–233] `[pewne]`

| adres | przeznaczenie | początkowo |
|---|---|---|
| 0 | ULR (nielegalny, SDY) | — |
| 1 | ślad SLR | — |
| 2 | używa SUB | — |
| 3 | wskaźniki (ładowane z monitora); rejestr kluczy w JL | — |
| 4 | skok przy przekroczeniu zakresu normalizacji (zmiennoprzecinkowe) | `STO 504` |
| 5 | skok przy dzieleniu zmiennoprzecinkowym przez zero | `STO 505` |
| 6–11 | wejścia P06–P11 (przyczyna 506 przy nieustawieniu) | nieokreślony w 7.12.1 |
| 16–30 | wejścia P16–P30 | `STO 511` |
| 31 | wejście P31 | `SSL 128` |
| 38 | adres ostatniego słowa dołączonego SWW +1 | — |
| 57 | górna granica dla dołączanych SWW | pojemność PAO zestawu |
| 123 | początek obszaru podprogramów sterowanych przez SO | pojemność PAO |
| 124 / 125 | początek programu w PAO / PB | standardowy |
| 126 / 127 | pojemność PAO / PB zestawu | — |
| 128–191 | rozdzielacz i skorowidz symbolicznych we/wy | — |
| 192–255 | lista dołączeń we/wy | — |
| 256–555 | podprogram i dekoder symbolicznego wejścia 0 | — |
| 556–855 | podprogram i dekoder symbolicznego wyjścia 0 | — |

### 7.2. Przyczyny zakończenia programu [KO 228–230]

0–399 stop w programie (parametr STO), 400 błędny parametr WEOT, 401 brak PAO, 402 brak bębna, 403 brak translatora, 404 TRAN przy wciśniętym kluczu 1; **501–541** błędy wykonania (w tym 504 zakres normalizacji, 505 dzielenie przez zero, 506/511 niezainicjowane rozkazy programowane, 512 nielegalny rozkaz lub SDY z błędnym parametrem, 513 wyczerpano czas, 514 wyrzucony przez operatora, 515/516/522/525/529/531/541 błędne parametry SDY, 524/526/530/540 błędy TM, 527 bufor monitora). Brak numeru 528. Pełna lista: KO 228–230.

---

## 8. Zestawienie z rozkazami dopuszczalnymi we wstawkach SAS (G, Dodatek E)

G 335–337 (druk 327–329) zawiera **93** pozycje: skrót, wartość (zapis `k/8` lub `48/8+n/14` = ten sam podział bitów co w KO) i nazwę.

**Liczność [wniosek]:** 93 = 71 nazw rozkazów + 22 rozkazy programowane (P06–P11, P16–P31). Z 71 nazw 69 to rozkazy z listy legalnych KO 3.4.2 (z NNR, STO i ZZR), a dwie to **OWW** i **PLA**, które KO uznaje za nielegalne.

**Różnice względem KO:**

| Temat | KO | G Dodatek E |
|---|---|---|
| **PLA** | nielegalny (48/13) | **jest** w tabeli (`48/8+13/14`, „pisz do rejestru lampek”) |
| **OWW** | grupa nielegalna, 16 rozszerzeń | **jest** jako jeden rozkaz `63/8+0/14` („operacja wejścia-wyjścia”); pojedynczych NAS…CBP **brak** |
| **PDG** | nielegalny, 48/9 | **brak** |
| **STO** | nielegalny (48/33), ale w KO 3.4.2 wymieniony | **jest** (`48/8+33/14`) |
| **PMM** | kod 49 | `50/8` — ten sam wiersz co UMM (druk; G wskazuje „PMM i UMM oba mają kod 50/8”) `[sprzeczność]`; kod 49 w KO 226 |
| **ZZR** | 48 | `48/8+0/14` |
| **NNR** | 48/63 i inne parzyste | `48/8+63/14` |
| **Pkl** | „P_kl 6≤kl≤11 lub 16<kl≤31 [?]” | P06–P11 i P16–P31 (zgodne z KO 226; „16<” z KO 83 to najpewniej „16≤”) |
| **SDY** | 1 | `1/8` („operacja zewnętrzna”) |
| nazwy | pełne nazwy w KO (np. „Dziel akumulator i mnożnik”) | inne sformułowania („dziel AM”, „skocz po odjęciu od B”, „skocz i umieść w B”) — bez znaczenia dla kodu |

Wszystkie pozostałe pozycje mają **te same kody** w obu źródłach: porównanie 93 wierszy G z tablicami KO 7.10.1 i 7.10.2; jedyna różnica to PMM. Nazw KO nieobecnych w G: tylko PDG (oraz podrozkazy OWW) `[pewne]`.

Wniosek: lista G to **rozkazy legalne KO + PLA + OWW** (dla użytkownika wstawek SAS) bez PDG i bez osobnych OWW; wstawki SAS mogą więc w praktyce użyć nielegalnych PLA i OWW tylko w programach z F=1 (poza SO), co przy F=0 skończy się przerwaniem `[wniosek]`.

---

## 9. Wskazówki dla implementacji (emulatora)

1. **Dekoder**: `kod = (w>>15)&63`; dla kodu 48 i 63 `roz = (w>>9)&63`, `par = w&255`, STO: `par9 = w&511`; dla SDY `par = w&0x7FFF`. Parametr rozkazów typu „a” przechodzi przez obliczanie adresu efektywnego ([architektura.md](architektura.md) §4); dla ZZR/OWW/STO/SDY wartość `ad` jest parametrem, a **adresu nie dodaje się do D** (parametr, nie adres pamięci).
2. **Znak-moduł i ±0**: DOA/ODA/DOB/ODB/DOM/ODM wg §1.3; `POB` i `SZA` rozróżniają ±0 (SZA: a=0 dla obu zer); `SMA` testuje tylko A_0; `SOB` — `b=0` (zarówno +0, jak i −0 `[wniosek]`).
3. **Nadmiar N** jest kumulowany: `N := N ∨ …` (zeruje PZN, przerwanie). Wynik poza rejestrem obcinaj do 23 bitów modułu; przeniesienie ustawia N.
4. **Dzielenie DZD**: dziel am (47 bitów) przez pao(x); iloraz do M, reszta do A; **warunek** `|pao(x)|>|a|` zapewnia, że iloraz mieści się w 23 bitach; w przeciwnym razie `LR+1` bez zmiany rejestrów.
5. **Zmiennoprzecinkowe**: zaimplementuj normalizację, 38-bitowy ułamek, wykładnik w M_16–23 z znakiem w M_0; sprawdzenie `|w|>255` po działaniu; skoki do słów 4 i 5.
6. **SDY**: dla emulatora „użytkowego” zrealizuj L-owe SDY po stronie hosta; zachowaj konwencje powrotu `LR+k` (nie przesuwaj o słowa danych). Pamiętaj o rozkazach „Pkl”, które nie wykonują skoków `LR:=4/5`.
7. **Rozkazy nielegalne przy F=0** (STO, PDG, PLA, OWW) → `PAO(0):=ULR, F:=1, LR:=40` (emulator SO może zamiast tego zakończyć program).
8. **Test zgodności**: tablica 7.10.1/7.10.2/7.10.3 (KO 226–227) ma 33+16+8 wartości do zaimplementowania i porównania z G Dodatek E (93 rozkazy).

---

## 10. Pytania otwarte

1. **OWW**: brak opisów działania NAS, PZS, PRP, CRP, PTB, CTB, PBP, CBP, PRA, CRA, PTA, CTA oraz rejestrów kanału (KO 86–88: tylko „Operacja OWW”). Nie da się wiernie zaimplementować; wystarcza model przesłań SDY.
2. **Pkl**: dokładne znaczenie `x` w opisie P_kl i sposób przekazania argumentu do podprogramu (KO 83) są niejasne; zob. SAS41 21–23 (PROD jako rozwinięcie makro) [wniosek: w SAS rozkaz programowany to makro, ale w maszynie to wejście przez słowa 6–31].
3. **P12–P15**: kody 12–15 zajęte przez DOZ…DZZ; GZA 93 mówi o 16 rozkazach programowanych w rodzinie i „18 w ZAM-51”, a KO/G wymieniają 22 (P06–P11, P16–P31) `[sprzeczność]`.
4. **Warunek 16 ≤ kl** w KO 83 (`16 < kl ≤ 31 [?]` z oznaczeniem niepewnym) kontra P16 w KO 226 i G 336.
5. **Sprzeczność numeracji urządzeń TM** (czytanie/pisanie) między KO 172 a JL 39 (§4.1).
6. **„Podaj definicję przesłania”**: oba przypadki wracają `LR+2` w druku KO 95; prawdopodobnie (a) `LR+1` lub różna wartość; nie rozstrzygnięto. Także zapis `PAO(apao):=ZX(np).2^17+1`.
7. **`SDY inicjuj`** dla TM i bębna: dokładna rola `1/3+abeb` i kolejność aktualizacji BTM; opis niepełny dla urządzeń innych niż TM (czytnik kart: „nie czekaj na zwolnienie”).
8. **Zero zmiennoprzecinkowe** i znak zera wyniku DOZ/ODZ: nie podano; JL 49 rysuje „−255” w bitach 40–47 przy bicie 24 = 0.
9. **Niedomiar** (wykładnik < −255): KO wspólnie „|am_w|>255 → LR:=4”; JL 49 mówi o niedomiarze jako osobnym przypadku (zamiana na zero przy „niweluj nadmiary: tak”). Nieznane, czy wykładnik poniżej −255 daje skok do 4, czy zero.
10. **SOB**: czy B=−0 liczy się jako zero (opis „b=0”, ale „B a nie b”)?
11. **Zegar do AM**: `M_1-6:=RZ_23-29` łączy 6 bitów z 7 (KO 114).
12. **Liczba SDY w tabeli**: „przeadresuj” i inne pozycje powtórzone w druku; parametry kilku TM (np. „Otwórz TM”) wymagają danych (wskaźnik dostępu, `apao`), których kolejność w słowach po SDY jest podana tylko rysunkiem tekstowym.
13. **Wstawki SAS (G)**: czy translator dopuszcza PLA/OWW tylko z odpowiednim F, nie wiadomo.
14. **ODM**: KO pisze `a:=a−m'`, a DOM `a:=a+m'`. Jeśli `m'` to przeniesienie ze znakiem wyniku `m−pao(x)`, arytmetycznie poprawne jest `a:=a+m'` w obu rozkazach. Emulator (`zam41/cpu.rs`) dodaje `m'` w obu `[wniosek]`; dosłowne `a−m'` miałoby sens tylko przy `m'` jako pożyczce.
15. **NOR**: przy `am` o 46 bitach modułu (A_1–23, M_1–23) normalizacja z `2^rob ≤ |am| < 2^(rob+1)` wymaga przesunięcia o `45−rob`, czyli tyle, ile korekta `b:=b+(45−rob)`; druk podaje `am·2^(46−rob)`. Emulator przesuwa o `45−rob` `[wniosek: literówka druku]`. Kierunek korekty B (`+`, choć przesunięcie w lewo zmniejsza wykładnik) wzięty dosłownie.
16. **SUB**: opis KO 85 („skocz i umieść w B: `B:=PAO(2), LR:=x`”) czyta B ze słowa 2, a §7.1 mówi tylko „2: używa SUB”. Nazwa i parowanie z `SLR` (ślad w słowie 1) sugerują, że `SUB` mógłby zapisywać ślad powrotu (tu w B lub w słowie 2), a nie ładować B ze słowa 2; wtedy nie dałoby się wywołać podprogramu z powrotem przez B. Emulator (`zam41/cpu.rs`) realizuje wzór dosłownie `[wniosek]`. Do sprawdzenia w KO 85 i w druku rysunku.
