# ZAM-41: architektura maszyny

Rozdział opisuje maszynę ZAM-41 z punktu widzenia programisty i autora emulatora: organizację, rejestry, format rozkazu, adresowanie, formaty danych, przerwania i ochronę pamięci. Lista rozkazów jest w [rozkazy.md](rozkazy.md). Wszystko dotyczy dialektu **ZAM-41** (ZAM-2 ma słowo 36-bitowe i inny format rozkazu; tu pominięty).

**Źródła.** Główne: **KO** (Wierzbowski, *Kompendium oprogramowania*, 1973), rozdz. 1 (PDF 11–37) i 3 (PDF 59–74). Pomocnicze: **JL** (rozdz. 7, PDF 31–42), **SAS41** (zapis liczb i adresów, PDF 11–14), **G** (Dodatek E). **GZA** (*Od GAM-a do ZAM-a*, 2020, w tym cytaty z Wikipedii) jest **źródłem wtórnym** i używam go tylko tam, gdzie KO milczy; takie miejsca są oznaczone „(wtórne)”.

Konwencje: bity numerowane **od lewej, bit 0 = najstarszy** (waga 2^23 w słowie 24-bitowym); bit k ma wagę 2^(23−k) [KO 60–61]. Pewność: `[pewne]`, `[jedno źródło]`, `[wniosek]`, `[sprzeczność]`.

---

## 1. Ogólna organizacja

ZAM-41 to maszyna tranzystorowa II generacji, pamięć operacyjna ferrytowa, arytmetyka dwójkowa stało- i zmiennoprzecinkowa, **słowo 24-bitowe**, rozkaz zawsze w jednym słowie, rozkazy jednoadresowe z trzema rodzajami modyfikacji adresu (D, B, P), wbudowane przerwania, zegar, rejestry blokad D i G, dwie grupy rozkazów (legalne i nielegalne) [KO 11–12] `[pewne]`.

Składniki: jednostka centralna (arytmometr, PAO, sterowanie centralne, zegar), **kanały**, urządzenia we/wy i pamięci zewnętrzne; łączą je **szyna pamięci (SP)** i **szyny wejścia-wyjścia (SW)** [KO 12–13] `[pewne]`. Arytmometr i każdy kanał mają własną szynę SW. Na rys. JL (PDF 34) do szyny arytmometru podłączone są: stolik operatora, czytnik i dwa perforatory taśmy, monitor, drukarka; do kanału 1: dwie stacje TM i bębny; do kanału 2: dwie stacje TM i czytnik kart [JL 34] `[jedno źródło]` (konfiguracja przykładowa, nie reguła).

### 1.1. Pamięć operacyjna (PAO)

| Cecha | Wartość | Źródło |
|---|---|---|
| słowo | 24 bity (+ bit parzystości, niewidoczny dla programu) | [KO 11; GZA 80 (wtórne)] `[pewne]` |
| moduł | 4k = 4096 słów, rdzenie ferrytowe | [KO 15; JL 32] `[pewne]` |
| cykl pamięci | 10 µs | [KO 15] `[pewne]` (GZA 80: „6 lub 10 µs”, dostęp 3,5 lub 6 µs, wtórne) |
| adres bezpośredni | 15 bitów = 32k słów (8 modułów) | [KO 15] `[pewne]` |
| adres efektywny | 18 bitów = 256k słów (teoretyczne maksimum) | [KO 15, 36] `[pewne]` |
| typowa pojemność | 20k = 20480 słów | [KO 16; JL 32] `[pewne]` |

W JL podział PAO 20k: 0–856 system operacyjny (SO), 856–15872 obszar programisty (~15 000 słów), 15872–20480 „supervisor” [JL 32] `[jedno źródło]`. Mapę słów 0–855 zarezerwowanych dla SO opisuje [rozkazy.md](rozkazy.md) §7 (KO 231–233). `[sprzeczność]` drobna: GZA 80 podaje moduły po 8k i zakres 8–256k; KO i JL mówią o modułach 4k.

### 1.2. Pamięć bębnowa

- 1–3 (lub więcej) bębnów; każdy ma **128 ścieżek po 256 lub 512 słów** (32k lub 64k słów); adres bębnowy 0–32767; słowo bębna to 24 bity informacji + 5 kontrolnych + 2 techniczne [KO 31] `[pewne]`.
- Obroty 1500/min (40 ms/obrót, średnie oczekiwanie 20 ms), przesłanie słowa ok. 156 µs (~6400 słów/s) [KO 31] `[pewne]`; JL: 2 bębny po 32768 słów, 6000 słów/s, dla programisty ~42 000 słów [JL 32] `[pewne]`.
- Przesyła się **bloki** zaczynające się od dowolnego słowa i dowolnej długości; grupy ścieżek mają blokadę zapisu (klucz) [KO 31–32] `[pewne]`.
- Bęben systemu (BBS) i bęben podstawowy/użytkownika (BBM) są dla programu po jednym urządzeniu, niezależnie od liczby bębnów [KO 172] `[pewne]`.

### 1.3. Kanały

Kanał autonomicznie przesyła bloki słów między PAO a urządzeniem, niezależnie od arytmometru. Ma własne rejestry i wskaźniki, ustawiane i odczytywane rozkazami grupy **OWW** (nielegalne); po zakończeniu przesłania zgłasza przerwanie [KO 17] `[pewne]`. Programista użytkowy nie używa OWW, lecz „przesłań” zdefiniowanych przez SDY (rejestr warunków ZX(np), numery np 0–31; zob. [rozkazy.md](rozkazy.md) §4) [KO 125–127].

### 1.4. Urządzenia wejścia i wyjścia

| Urządzenie | Dane | Źródło |
|---|---|---|
| **czytnik taśmy** | CT 1001 (ZMP Błonie, ~1000 rządków/s), TR-5B (Ferranti) lub TR-6 (ICL) (~300/s); taśma 5–8-kanałowa. Rządek dopełniany zerami do 8 bitów; do słowa/akumulatora wchodzi **po jednym rządku** (na bity 16–23, reszta zerowana) albo **po trzy rządki** (bity 0–7, 8–15, 16–23). Zwykle dwa czytniki (jeden przez stolik, drugi przez własny moduł) | [KO 18–20; JL 39] `[pewne]` |
| **dziurkarka (perforator) taśmy** | Facit PE 1500 (czasem D 102 Błonie), 5–8 kanałów, 150 rządków/s; zwykle dwie; rządki wyprowadzane „odwrotnie” do wprowadzania. Odczyt OCR miejscami niepewny | [KO 26; JL 39] `[jedno źródło]` |
| **czytnik kart** | CK-2 (mechanizm Elliott B42), CK-3 (B46), CK-3 beta; 400 kart/min. Kolumna (12 dziurek) → **jedno słowo**, obraz na bitach 0–11, reszta 0; koniec karty sygnalizuje kolumna z 12 dziurkami. CK-2 pomija kolumny puste i czyta karty 80 i 90 kolumn; CK-3 tylko 80; CK-3 beta z przełącznikiem 80/90 | [KO 20–22] `[pewne]` |
| **monitor dalekopisowy** | dalekopis Lorenz LO15B lub LO133, **kod międzynarodowy nr 2**, z czytnikiem i perforatorem; wejście i wyjście małych ilości danych; własny moduł kluczy i lampek (rys. 6) | [KO 22] `[pewne]` |
| **drukarka wierszowa** | DW-2 i DW-2E (mechanizm ICL 666), wcześniej DW-1. Do 120 znaków w wierszu, 1–6 warstw, 6 lub 8 wierszy/cal, ~600 (praktycznie) lub 1100 (teoretycznie) wierszy/min, 66 lub 72 wiersze na stronie. Repertuar 64 znaki graficzne + NL, CR, FF. **DW-2**: A–Z, Ą Ć Ę Ł Ń Ó Ś Ź Ż, 0–9, `+ - / * : ; . ,`, `( ) [ ] < = >`, `Ø ´ _`, spacja. **DW-2E**: A–Z, Ą Ć Ę Ł Ó Ś Ż, cyfry, te same znaki, oraz `\| # % "`, `´`, spacja (bez Ń Ź Ø _). Wysuw papieru steruje 8-kanałowa taśma w pętli | [KO 22–24, 234] `[pewne]` |
| **taśma magnetyczna PT-2** | 1/2", 9 ścieżek (8 + kontrolna), gęstość 8 lub 16 rządków/mm, 16 lub 32k rządków/s, przesuw 200 cm/s, przewijanie 500 cm/s, przerwa międzyblokowa 38 mm, start 6 ms, stop 8 ms, szpula rzędu 10 mln znaków; zwykle 5–7 jednostek (JL: do 5–6 stacji TMA–TMF). Blok zmiennej długości (co najmniej 3 słowa); **słowo = 3 kolejne rządki**. Blokada zapisu kluczem | [KO 32–33; JL 39] `[pewne]` |

Numery i symbole urządzeń (CPA, DPA, DWA, BBS, BBM, TMA…TMF, CKA; numery uz/us) są w [rozkazy.md](rozkazy.md) §4.1. Zestawy kluczy i lampek poszczególnych modułów (rys. 3–7, 9) są tylko rysunkami [KO 19–25, 32]; dla emulatora istotne są tylko: „zgłoszenie operatora” (przerwanie), „gotów/niegotów”, „praca”.

### 1.5. Stolik operatora

Opis kluczy (KO 26–31, rys. 8) `[pewne]`:

| Element | Działanie |
|---|---|
| 24 lampki (górny rząd) | w pracy: zawartość rejestru lampek ładowana rozkazem PLA (tylko 8 bitów, `L:=A_16-23`); w zatrzymaniu: rejestr wybrany kluczem A/M/B/L/R |
| 24 klucze dwustabilne | wciśnięty = 1; program odczytuje je rozkazem **CKA** (A := rejestr kluczy); przy zatrzymanej maszynie klucz ŁADUJ wprowadza je do wybranego rejestru |
| A, M, B, L, R | wybór rejestru: akumulator, mnożnik, B-rejestr, licznik rozkazów, rejestr rozkazów |
| ŁADUJ | wpisuje klucze do wybranego rejestru; gdy żaden nie wybrany, zeruje „określone rejestry” |
| **F** | klucz reżimu: wciśnięty zapala wskaźnik legalności; w części egzemplarzy odłączony; pod SO nie powinien być wciśnięty |
| ZGŁOSZENIE OPERATORA | przerwanie programu (jeśli wskaźniki pozwalają) |
| PRL | wpisuje A do słowa o adresie LR, potem LR := LR+1 |
| WYK. ROZKAZ | wykonuje rozkaz z rejestru rozkazów (rejestry niezwiązane z rozkazem bez zmian; bez skoku LR się nie zmienia) |
| CYKL | jeden cykl: pobranie rozkazu spod LR, zmiana LR, wykonanie |
| START / STOP | uruchomienie / zatrzymanie |
| WPROWADZ. | czyta z czytnika 6 rządków taśmy 5-kanałowej (rządek „liczy się”, gdy ma dziurkę w kanale specjalnym), składa je po 4 bity w A (bity 0–3 … 20–23), zapisuje A pod adres LR, LR := LR+1 (ładowanie początkowe, „ściągaczka”) |
| PRACA | lampka: maszyna pracuje |
| CZYTNIK | włącza/wyłącza zasilanie czytnika przy stoliku |

W stoliku jest też zegar i głośnik. W JL rejestr kluczy dla programu SAKO jest „fikcyjny”: zajmuje słowo PAO 3, numer klucza = numer bitu słowa, a start programu zeruje go [JL 92] `[jedno źródło]`; KO opisuje słowo 3 jako „wskaźniki; słowo to może być ładowane z monitora” [KO 231] `[pewne]`.

---

## 2. Rejestry

Źródło: tabela KO 64–67 (pkt 3.2) `[pewne]` o ile niżej nie zaznaczono.

| Symbol | Nazwa, funkcja | Bity |
|---|---|---|
| **A** | akumulator; znak (bit 0) + 23 bity | 1+23 |
| **M** | mnożnik; znak + 23 bity | 1+23 |
| **AM** | akumulator długi (A i M); do liczb stałoprzecinkowych 46-bitowych i zmiennoprzecinkowych | 2+46, bity 0–47 |
| **B** | B-rejestr (modyfikator/indeks), znak + 23 bity; w modyfikacji adresu używane bit znaku i bity 6–23 | 1+23 |
| **LR** | licznik rozkazów (adres wykonywanego rozkazu) | 15, bity 9–23 |
| **RR** | rejestr rozkazów | 24 |
| **N** | wskaźnik nadmiaru; ustawiany przez operacje (`N := N ∨ przeniesienie`), zerowany rozkazem PZN i przy przerwaniu | 1 |
| **F** | wskaźnik legalności: F=0 program użytkowy, F=1 superwizor | 1 |
| **D**, **G** | blokada dolna i górna | po 11 (odczyt z A/M bity 6–16) |
| **L** | rejestr lampek | 8 |
| **DATA** | rok: bity 0–8 (0<ROK<100), dzień roku: bity 9–23 (0<DZIEŃ<367); wprowadza operator przy starcie SO | 24 |
| **ZEG** | zegar rzeczywisty, +1 co 0,02 s | 29, bity 1–29 |
| **ZX[i]**, i=0…31 | rejestry warunków przesłań zewnętrznych (suma flag, zob. rozkazy §4.2) | 7, bity 11–17 |
| **BTM** | licznik bloków TM, osobny dla każdej jednostki | 24 |
| **ULR** | „uzupełniony licznik rozkazów”, zapisywany w słowie pamięci: **bit 2 = 1, bit 5 = N, bity 9–23 = LR**, reszta 0 | 24 |

Uwagi:
- Przy opisie rozkazów KO traktuje rejestry w dwóch interpretacjach: jako **ciąg bitów** (duże litery: A, M, B, PAO(x); bit 0 jest tu najstarszą cyfrą 2^23) i jako **liczbę ze znakiem** (małe: a, m, b, pao(x); bit 0 = znak, bity 1–23 = moduł) [KO 70–71] `[pewne]`. Liczby są **znak-moduł**, więc istnieje **+0 i −0** (reguły znaku zera: [rozkazy.md](rozkazy.md) §1.3).
- Przeniesienia oznaczane apostrofem: `A'=1`, gdy wynik przekroczył zakres A; `m'` = +1/−1/0 (z znakiem) dla mnożnika [KO 72–73] `[pewne]`. Wynik przekraczający rejestr jest **obcinany od strony najstarszych bitów** [KO 72] `[pewne]`.
- ULR ma bit 2 = 1, czyli (gdyby wykonać go jako rozkaz) bit pośredniego adresowania P; bit 5 mieści się w polu kodu. Rozkaz **WRO** odtwarza N z bitu 5 i LR z bitów 9–23 (+1) [KO 85] `[pewne]`.
- Tylko LR, A, M, B, N (oraz kanałowe ZX i BTM przez SDY) są widoczne dla programu użytkowego; D, G, F, L zmienia wyłącznie superwizor (rozkazy nielegalne PDG, PLA, klucz F).

---

## 3. Format rozkazu

### 3.1. Postać podstawowa (kod 6-bitowy, argument 15-bitowy)

```
bit:   0   1   2   3 ........ 8   9 ................ 23
      [D] [B] [P] [   KOD (6)   ] [   ARGUMENT (15)   ]
```

- **D** (bit 0): bit D-modyfikacji; „nie ma wpływu na wykonanie rozkazu w programie użytkownika”, służy m.in. do znakowania rozkazu do przeadresowania (SDY „przeadresuj”) [KO 60] `[pewne]`. JL nazywa ten bit „znakiem rozkazu” [JL 26] `[jedno źródło]`.
- **B** (bit 1): modyfikacja B-rejestrem [KO 60; JL 26] `[pewne]`.
- **P** (bit 2): adresowanie pośrednie [KO 60; JL 26] `[pewne]`.
- **KOD** (bity 3–8): 0–63 (tablica 7.10.1: [rozkazy.md](rozkazy.md) §2).
- **ARGUMENT** (bity 9–23): adres lub parametr; wartość 0–32767.

Wartość słowa: `D·2^23 + B·2^22 + P·2^21 + KOD·2^15 + ARG` `[wniosek]` (z wag bitów). Zapis ósemkowy: 8 cyfr na słowo (3 bity na cyfrę), np. `33 = 00000041` [JL 26] `[pewne]`.

### 3.2. Postać z rozszerzonym kodem (KOD = 48 ZZR lub 63 OWW)

```
bit:   0   1   2   3 ........ 8   9 ...... 14   15   16 ........ 23
      [D] [B] [P] [ KOD=48/63 ] [ROZSZERZENIE(6)] [N] [PARAMETR (8)]
```

- Rozszerzenie kodu (bity 9–14) wyznacza operację razem z KOD; „N” (bit 15) nie wpływa na wykonanie; PARAMETR (bity 16–23) to licznik przesunięć, maska albo stała [KO 60–61] `[pewne]`.
- **Wartość słowa**: `KOD·2^15 + ROZSZ·2^9 + N·2^8 + PAR`. Zapis „48/21” w KO oznacza KOD/ROZSZERZENIE; G zapisuje to jako `48/8+21/14` (liczba z najmłodszym bitem na pozycji 8 i 14, zob. §3.4) [KO 73; G 335] `[pewne]`.
- Wyjątek: **STO** ma 9-bitowy parametr (bity 15–23, czyli łącznie z „N”) [KO 84, 88] `[pewne]`.
- Przy obliczaniu adresu efektywnego rozkazu ZZR/OWW bity 9–23 wartości ad są traktowane jako rozszerzenie kodu i parametr, a nie adres [KO 70] `[pewne]`.

### 3.3. Trzy grupy rozkazów wg długości części adresowej

15-bitowy adres (kod 6-bitowy), 8-bitowy adres/parametr (kod 12-bitowy: 48 lub 63 + rozszerzenie), bezadresowe (kod 6- lub 12-bitowy) [KO 36] `[pewne]`. Ostatnie 15 bitów nazywa KO **pseudoadresem**; może być zmodyfikowany i rozszerzony do 18 bitów.

### 3.4. Zapis „a/k” w SAS i w opisie SDY

W SAS i w parametrach SDY liczba całkowita `a/k` oznacza `a · 2^(23−k)`, czyli a z najmłodszym bitem na pozycji k (numeracja od lewej). Liczby oddziela się plusem i sumuje: `1/10+uz/17+np` = `2^13 + uz·2^6 + np` [SAS41 11 (definicja ⟨całkowita⟩/⟨pozycja⟩), SAS41 12] `[pewne]`. G Dodatek E zapisuje kody tak samo (`38/8` = kod 38 na bitach 3–8; `48/8+15/14`) [G 335] `[pewne]`.

### 3.5. Zapis w SAS (skrót; dalej w osobnym rozdziale o wstawkach)

W SAS rozkaz to `⟨część operacyjna⟩ ⟨wyrażenie adresowe⟩`; części operacyjne rozkazów maszyny są trzyznakowe [SAS41 8, 15]. Znak `+` po adresie ustawia bit B (modyfikacja), `*` bit P (pośrednie), `=` oznacza, że argumentem jest **wartość** adresu, nie zawartość miejsca; wartość wyrażenia adresowego ≥ 2^15 czyni operację niezdefiniowaną [SAS41 13–14] `[pewne]`. Przykłady: `UMA ALFA`, `PZA A + 5 +`, `UAD X*` [SAS41 8, 15, 22].

---

## 4. Obliczanie adresu efektywnego

Źródło: rys. 11 i opis (KO 68–70) oraz KO 36–37 `[pewne]`, uwagi o niepewnych odczytach niżej.

Oznaczenia KO: `ad` (18-bitowy rejestr adresu, bity 6–23), `m`, `p` (bity B i P), `w` (licznik pośrednich), `b` = B bez bitów 1–5 (znak + bity 6–23).

```
ad := bity 9–23 rozkazu;  m := bit 1;  p := bit 2;  w := 6
powtarzaj:
    jeśli m = 1:
        ad := ad + 2·b   gdy rozkaz ∈ {DOZ, ODZ, MNZ, DZZ, UAD, PAD}
        ad := ad + b     w pozostałych
        jeśli ad < 0 (wg rysunku "ad > 0" -> NIE): ad := ad + 2^18
    jeśli p = 0: koniec
    jeśli w = 0: rozkaz NIELEGALNY (patrz §6)
    s := PAO(ad)                                  # słowo pośrednie
    m := bit 1 słowa s;  p := bit 2 słowa s
    ad := bity 9–23 słowa s    gdy bit 3 słowa s = 0
          bity 6–23 słowa s    gdy bit 3 słowa s = 1     (odczyt niepewny, zob. §10)
    w := w − 1
```

Następnie, **jeśli adres efektywny jest adresem pamięci** (nie parametrem), dodaje się zawartość D:
- gdy **F = 0**: zawsze;
- gdy **F = 1**: tylko gdy bit 0 (D) rozkazu = 1 [KO 37] `[pewne]`.

Wnioski i wyjaśnienia:
- Indeksowanie używa 18 ostatnich bitów B **z uwzględnieniem znaku B**; w rozkazach dwuwyrazowych (UAD, PAD) i zmiennoprzecinkowych dodaje się **podwójne** b (B liczy się w jednostkach pozycji słowa długiego) [KO 36–37, 69, tabela rozkazów] `[pewne]`.
- Modyfikacja i pośrednie adresowanie mogą się powtarzać na każdym poziomie; „nie więcej niż 7 razy”; dłuższy łańcuch jest nielegalny **także przy F=1** [KO 34–35, 37] `[pewne]`. Rysunek startuje z w = 6 (zob. pytanie otwarte o 6 vs 7).
- Wszystko to zmienia tylko rejestry sterowania, nie pamięć [KO 37] `[pewne]`.
- Adres 15-bitowy bez B i P sięga 32k słów; z B lub P do 256k (18 bitów) [KO 15, 36] `[pewne]`.
- D dodawane do adresów pamięci pozwala programowi użytkowemu działać niezależnie od położenia w PAO (wieloprogramowość) [KO 44] `[pewne]`. Czy D jest dodawane jako `128·D`, zob. §6.

---

## 5. Formaty danych

Szczegóły arytmetyki, zakresów i zaokrąglania: [../sako/03-liczby-i-arytmetyka.md](../sako/03-liczby-i-arytmetyka.md). Tu tylko układ bitów [KO 60–63].

| Postać | Układ | Zakres / uwagi |
|---|---|---|
| **liczba krótka** (1 słowo) | bit 0 = znak (0 plus, 1 minus), bity 1–23 = moduł (liczba całkowita) | −8388607…+8388607; istnieją ±0 |
| **liczba długa** (2 słowa) | słowo 1: znak + 23 bity starsze x, słowo 2: znak + 23 bity młodsze y; moduł = 8388608·x + y; **znaki obu słów powinny być jednakowe** | ±70368744177663 (2^46−1) |
| **zmiennoprzecinkowa** (2 słowa, 48 bitów) | bit 0 = znak ułamka Zu; bity 1–23 + 25–39 = 38-bitowy moduł ułamka x (**wartość = x·2^−38**, najstarszy bit to pierwszy po przecinku); bit 24 = znak wykładnika Zw; bity 40–47 = moduł wykładnika (0–255). Wartość `z = 2^w · u` | `2^-255(1−2^-38) ≤ \|z\| ≤ 2^255(1−2^-38)`, ok. 2·10^-77 … 5·10^76; dokładność ułamka 2^-38 ≈ 4·10^-12 |
| **tekst KW-6** | 4 znaki po 6 bitów: A bity 0–5, B 6–11, C 12–17, D 18–23 | kod KW-6: KO 174 |
| **tekst KW-8** | 3 znaki po 8 bitów: A 0–7, B 8–15, C 16–23 | kod KW-8: KO 175 |
| **inne** | dowolny podział bitów przez program | |

Zmiennoprzecinkowa **znormalizowana** (KO 72): `1/2 ≤ |u| < 1` albo `u = +0` i `w = −255`. JL dodaje, że wynik z **niedomiaru** (< 2^−256) bywa zastępowany „+0.0E+0”, zapisanym jako bity 0–23 zera, 24–39 zera, 40–47 „−255”, o ile włączono „niweluj nadmiary: tak” [JL 49] `[jedno źródło]`; rysunek JL jest sprzeczny z formatem KO co do bitu 24 (zob. §10).

Mantysa ma 38 bitów, a JL podaje mantysę 0,5 ≤ m < 1 i cechę −255…255 [JL 25–26] `[pewne]`. (GZA 93 podaje dla rodziny „wykładnik 9 bitów, ułamek 39 bitów”: to **zgodne** z KO — znak + 8 bitów, 1 + 38 bitów — tylko inaczej liczone; wtórne.)

Liczby ułamkowe stałoprzecinkowe (SAS: ⟨ułamkowa⟩, ⟨całkowita⟩/pozycja) zajmują 2 słowa (ułamek) lub 1 słowo (całkowita, oktalna); położenie przecinka określa „pozycja” m: wartość × 2^(23−m) [SAS41 11–12] `[pewne]`.

---

## 6. Przerwania i ochrona programów

### 6.1. Mechanizm

System przerwań opiera się na wskaźnikach **przyjęcia przerwań PP, PD i PI** (GZA 109, wtórne, nazywa je PP, PD, PT), wskaźnikach **zgłoszenia ZP0…ZP7**, zgłoszenia we/wy **ZW** i zgłoszenia kanału **ZK** [KO 33] `[pewne]`. Przy określonym układzie stanów maszyna:
1. kończy bieżący rozkaz, zeruje **N** i wpisuje wartości do niektórych wskaźników;
2. zmniejsza **LR o 1**;
3. wykonuje rozkaz **SSL** do ustalonego dla danego przerwania miejsca pamięci (SSL: `PAO(x) := ULR, LR := x+1`) [KO 33; SSL: KO 84] `[pewne]`.

Przy jednoczesnych zgłoszeniach kolejność przyjmowania jest ustalona (priorytety) [KO 33] `[pewne]`. Przyczyny: urządzenie lub kanał (koniec operacji), operator (klucz ZGŁOSZENIE OPERATORA), zegar [KO 35] `[pewne]`. GZA (rodzina ZAM, wtórne) podaje: „do LR wpisuje się 32+P, gdzie P to numer wskaźnika ZP o najwyższym priorytecie” oraz tabelę:

| priorytet | przyczyna (GZA 109, wtórne) |
|---|---|
| 1 | zbliżanie się słowa bębna do głowicy |
| 2 | koniec czytania kolumny karty |
| 3 | koniec czytania znaku, czytnik taśmy 2 |
| 4 | przepełnienie zegara |
| 5 | koniec czytania karty |
| (brak) | koniec perforowania znaku, perforator 2 |
| 7 | koniec czytania znaku, czytnik taśmy 1 |
| 8 | koniec druku wiersza i wysuwu, drukarka |
| 9 | koniec perforowania znaku, perforator 1 |
| 10 | koniec druku/przyjęcia znaku, monitor |
| 12 | koniec polecenia kanału TM |
| 14 | rozkaz nielegalny |
| 15 | klucz ZO lub błędy |

`[jedno źródło]` (wtórne; numeracja niekompletna). Zob. §10 o rozbieżności z „skok do 40”.

### 6.2. Rozkazy legalne i nielegalne, wskaźnik F

Rozkazy **nielegalne** działają zależnie od F. Przy **F=0** próba wykonania takiego rozkazu: **zapamiętanie ULR w słowie 0, F := 1 i skok do słowa 40** (praca podobna do przerwania) [KO 35] `[pewne]`. Przy **F=1** wykonują się normalnie. Do rozkazów nielegalnych należą [KO 35–36, 86–88] `[pewne]`:
- cała grupa **OWW** (KOD 63, 16 rozkazów),
- **STO** (stop), **PDG** (pisz w D i G), **PLA** (pisz lampki z A),
- rozkazy zmieniające pamięć **poza obszarem programu**, wyznaczonym przez 128·D i 128·G,
- rozkazy z pośrednim adresowaniem powtórzonym > 7 razy (nielegalne również przy F=1).

**SDY** (kod 1) jest rozkazem legalnym i służy do wejścia do systemu operacyjnego: `PAO(0) := ULR, F := 1, LR := 41`. Zapis `PAO(0)` dotyczy słowa 0 pamięci programu użytkownika, a `LR := 41` oznacza słowo 41 całej pamięci, bo przy F=1 nie dodaje się D [KO 88–89] `[pewne]`. Parametr SDY nie wpływa na sam skok; interpretuje go system operacyjny. STO przy F=0 kończy program z „przyczyną x” (x ≤ 511, parametr 9-bitowy) [KO 84, 88] `[pewne]`.

Zakończenie programu użytkownika kodami przyczyn 0–399 (stop w programie) i 400–541 (błędy; tabela w [rozkazy.md](rozkazy.md) §7) [KO 228–230].

### 6.3. Rejestry blokad D i G

D (dolna) i G (górna) to rejestry 11-bitowe; **PDG**: `G := A_6-16, D := M_6-16` (bity 6–16 to 11 najstarszych bitów 18-bitowego adresu, więc wartość odpowiada `128·D`, `128·G`) [KO 35, 87] `[pewne]` (odczyt „×128”) / `[wniosek]` (identyfikacja bitów 6–16 z górnymi bitami adresu). Zob. GZA 106–107 (wtórne): D = granica dolna dodawana do wszystkich adresów programu normalnego, G = długość programu normalnego, oba bity 6–16.

Dokładna reguła testu „poza obszarem” **nie jest podana** w KO; zob. §10.

### 6.4. Zegar

Zegar to rejestr (ZEG, 29 bity 1–29), zwiększany o 1 **co 0,02 s** (częstotliwość sieci). Jego **młodsze 6 bitów** zlicza do 63 i po przepełnieniu zeruje się, **zgłaszając przerwanie co 1,28 s** [KO 16–17] `[pewne]`. Program (superwizor) może wpisać wartość, odczytać ją i zablokować przerwania zegara; maszyna może pracować z odłączonym zegarem [KO 16–17] `[pewne]`. Dostępne dla programu: SDY „Podaj zegar do AM”, „Podaj godzinę do A”, „Podaj datę do A”, „Podaj datę kalendarzową do A” ([rozkazy.md](rozkazy.md) §4.3 g).

---

## 7. Wieloprogramowość (tylko co potrzebne emulatorowi)

SO generuje się dla określonej liczby jednocześnie wykonywanych programów, na ogół co najwyżej dwóch. Reżim A: zestaw 0 dostaje połowę PAO i bębna i połowę każdego rodzaju urządzeń; reżim B: zestaw 0 ma 4 jednostki TM; reżim C: cała maszyna dla jednego programu [KO 43–44] `[pewne]`. Adresowanie jest niezależne od położenia programu dzięki D [KO 44]. Emulator użytkowy (F=0, jeden zestaw) może pominąć podział.

---

## 8. Szybkość i czasy

- ok. **40 000 operacji/s** w obliczeniach stałoprzecinkowych [KO 11; JL 39] `[pewne]`; JL: dane ~50 000/s [JL 39]; GZA 80: „ponad 30 000” (wtórne) `[sprzeczność]` niewielka.
- Cykl PAO 10 µs [KO 15].
- Czasy pojedynczych operacji nie są podane w KO. GZA (wtórne, Tablica 1 i s. 93–94): stały przecinek 24 bity: dodawanie 20 µs, mnożenie 130 µs, dzielenie 160 µs; zmienny przecinek (ZAM-41): dodawanie ok. 350–450 µs, mnożenie 500–850 µs, dzielenie ok. 1100 µs `[jedno źródło, wtórne]`.
- SDY „godzina” i „zegar”: do 40 ms [KO 113–114].

---

## 9. Dane historyczne (jeden akapit)

ZAM-41 zaprojektował warszawski Instytut Maszyn Matematycznych jako jedyny seryjnie produkowany model rodziny ZAM (ZAM-11, 21, 31, 41, 51); komputer II generacji na germanowych tranzystorach stopowych, wyprodukowano **16 sztuk**; w modelu 41 rozkazy zmiennoprzecinkowe według Wikipedii/GZA są „realizowane przez ekstrakody” (programowane), podczas gdy KO opisuje je jako zwykłe rozkazy DOZ/ODZ/MNZ/DZZ [GZA 80, 85–86, 106 (wtórne); KO 76–78] `[sprzeczność]` co do realizacji sprzętowej, nie co do semantyki. Reszta historii: osobny plik.

---

## 10. Wskazówki dla implementacji (emulatora)

1. **Słowo = 24 bity**, wszystkie liczby **znak-moduł** (bit 0 znak). Trzeba modelować **±0**: reguły znaku zera po DOA/ODA/DOB/ODB/DOM/ODM (KO 116) wpływają na wynik porównań (POB) i skoków (SMA testuje wyłącznie bit 0).
2. Rejestry: A, M, B (24 bity), LR (15 bitów), N, F, D, G (11), L (8); odrębna reprezentacja ULR.
3. **Cykl rozkazu**: pobierz `PAO(LR)` (+D według F), wylicz ad (§4), wykonaj; „LR := LR+k” w opisach rozkazów oznacza **względem LR rozkazu** (skoki warunkowe +1/+2/+3 realizują przeskoki). Rozkazy typu Pkl, DOZ… wymagają osobnych reguł (zob. rozkazy.md).
4. Wynik poza zakresem rejestru jest obcinany; N ustawiane jako suma logiczna (`N := N ∨ …`), zerowane tylko przez PZN i przerwanie.
5. Kodowanie: `KOD = (w >> 15) & 63`; dla KOD=48/63 rozszerzenie `(w >> 9) & 63`, parametr `w & 255`; dla SDY parametr `w & 077777`.
6. **Emulator użytkowy** (SAKO/SAS bez własnego SO) może symulować SO „z góry”: SDY obsługiwać hostem (wyjście: monitor/drukarka/taśma), a STO i SDY nie zapisywać ULR w PAO, chyba że testy tego wymagają. Dla zgodności z programami używającymi słów 0–855 PAO (SO) trzeba zarezerwować ten obszar (KO 231–233).
7. Słowa PAO 4 i 5 pełnią rolę wektorów błędu zmiennoprzecinkowego (domyślnie `STO 504`, `STO 505`); słowa 6–11, 16–31 to wejścia rozkazów programowanych (domyślnie 16–30: `STO 511`; P31: `SSL 128`) — patrz rozkazy.md §5–§7.
8. Czytanie taśmy: rządek na bity 16–23 (zerując resztę słowa) albo po 3 rządki (24 bity); karta: kolumna → bity 0–11. Kody znaków: KW-6/KW-8 (KO 174–177) i kody zewnętrzne M-2/Ferranti.

---

## 11. Pytania otwarte

1. **Liczba poziomów pośredniego adresowania**: rys. 11 startuje z `w = 6` i przy `w = 0` i `p = 1` kończy nielegalnością (czyli 6 skoków pośrednich), a tekst mówi „nie więcej niż 7 razy” [KO 34–35, 37, 69 (rys. 11)]; GZA 108 (wtórne): „do 7 poziomów, 8. kończy”. `[sprzeczność]` 6 vs 7. Nierozstrzygnięte.
2. **Bit 3 słowa pośredniego**: warunek wyboru 15 lub 18 bitów („PAO_3(ad) = 0 → bity 9–23, = 1 → 6–23”) ma na rysunku niepewne nadkreślenie [KO 69 (opis rysunku [?])]; zgodnie z KO 37 „15 lub 18 bitów (w zależności od spełnienia dodatkowych warunków)”. Które bity i dlaczego bit 3 (pierwszy bit kodu)? `[jedno źródło, niepewne]`.
3. **Warunek znaku `ad > 0`** (rys. 11): przy ujemnym ad dodaje się 2^18; nie wiadomo, jak traktować ad ≥ 2^18 (obcięcie modulo 2^18 zakładamy `[wniosek]`) ani ad = −0.
4. **Test blokad D i G**: „wyznaczonym pomnożoną przez 128 zawartością D i G” [KO 36]; nie wiadomo, czy dozwolony obszar to `[128·D, 128·G)` w adresach fizycznych, czy `[128·D, 128·(D+G))` (GZA 106: G = długość). Nie podano też, czy D jest dodawane jako `128·D`. `[wniosek]`: tak (bity 6–16 w polu adresu).
5. **Przerwanie a „skok do 40”**: KO podaje skok do 40 dla rozkazu nielegalnego i do 41 dla SDY; GZA (wtórne) podaje `LR := 32+P` z P = 14 dla rozkazu nielegalnego (=46). Rozbieżne; nieznane adresy wektorów dla zegara, kanałów, operatora. `[sprzeczność]`.
6. **PI vs PT**: KO nazywa wskaźniki PP, PD, PI; GZA PP, PD, PT. Znaczenie PD/PI (przyjęcie przerwań „dyrygenta”/innych?) niewyjaśnione.
7. **Rozszerzenie kodu ZZR/OWW**: tablice dają tylko wartości **nieparzyste** (ZZR) i 0–7 (OWW); „niewymienione wartości = NNR” [KO 227]. Czy bit 14 rozszerzenia jest naprawdę częścią kodu, czy rozkazy mają wolny bit na pozycji 14? Źródła podają wartości dziesiętne rozszerzenia, więc przyjęliśmy zapis 6-bitowy `[wniosek]`.
8. **Wpływ N (bit 15)** w ZZR/OWW: „nie ma wpływu na wykonanie” [KO 61]; w STO jest częścią 9-bitowego parametru.
9. **Zero zmiennoprzecinkowe**: KO (znormalizowane zero: `u = +0`, `w = −255`) i JL (rysunek: bity 0–39 zera, 40–47 „−255”) dają niejednoznaczny wzór bitowy (bit 24 = znak wykładnika: 0 czy 1?). `[sprzeczność]` drobna.
10. **Czasy** poszczególnych rozkazów i dokładny czas cyklu rozkazu (1 czy 2 cykle PAO) nie są podane w KO.
11. **Kanały**: nie opisano rejestrów kanału ani znaczenia ZK; dla emulatora użytkowego wystarcza model „przesłania” (SDY), reszta niedostępna.
12. **Podprogramowa vs sprzętowa realizacja** DOZ/ODZ/MNZ/DZZ: [KO] i [GZA 85–86, 106 (wtórne)] różnią się; semantyka z KO.
