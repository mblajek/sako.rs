# Liczby i arytmetyka

Rozdział opisuje liczby języka SAKO: zapis w programie i w danych, reprezentację w słowie maszyny, typy wyniku działań, konwersje, zaokrąglanie, nadmiar oraz działania dwuprecyzyjne. Konwencje (dialekty, pewność, odsyłacze) są w [../README.md](README.md), identyfikatory źródeł w [../zrodla.md](zrodla.md). Odsyłacz `[G 22]` oznacza stronę **PDF** 22 źródła G.

**Główne źródła.**

- ZAM-41: G (PDF 22–29 liczby, 48–63 działania i przypisanie, 103 `GDY BYL NADMIAR`, 253 `NIWELUJ NADMIARY`, 314–322 dwuprecyzja, 325–327 Dodatek C, 390 błędy), JL (PDF 24–26, 73), SB (PDF 13–17), KO (PDF 61–63, 76–78, 231).
- ZAM-2: C1 (PDF 14–21, 30–32), W2 (PDF 95–98, 105–110, 122, 135–137), XYZ (PDF 11), F2 (PDF 17).
- M22: M22 (PDF 11, 13, 15, 17–19, 26, 52).

**Stan wiedzy w skrócie.** ZAM-41 i ZAM-2 mają *zasadniczo różną* arytmetykę. ZAM-41 liczy zmiennoprzecinkowo (liczba ułamkowa = 2 słowa po 24 bity), a ZAM-2 stałoprzecinkowo ze skalą wybieraną w programie (liczba ułamkowa = 1 słowo 36-bitowe). Zasady typów (`/` zawsze ułamkowe, wynik całkowity tylko z samych całkowitych) są wspólne.

---

## 1. Słowo maszynowe i typy danych

### 1.1. ZAM-41 (24-bitowe)

- Słowo = 24 bity, numerowane **od lewej 0–23**; bit 0 jest bitem znaku (0 = plus, 1 = minus) [pewne] [JL 24; KO 61; G 27].
- „Słowo krótkie” = 1 słowo (24 bity), „słowo długie” = 2 kolejne słowa (48 bitów) [G 26, 25] (G: „Ciąg 24 bitów będziemy nazywać krótkim słowem maszyny albo po prostu słowem maszyny zaś ciąg 48 bitów będziemy nazywać długim słowem maszyny”).
- Bity słowa długiego numeruje się na dwa sposoby: osobno w każdym słowie krótkim (0–23, 0–23) albo ciągle 0–47 [G 28]. W numeracji ciągłej bit znaku drugiego słowa ma numer 24 [KO 62; JL 25].
- Typy danych w programie: całkowite (1 słowo), ułamkowe (2 słowa), oktalne krótkie (24 bity), oktalne długie (48 bitów) [G 22, 25, 26, 28].
- Kolejność oktalnych cyfr: jedna cyfra to 3 bity, 8 cyfr na słowo, cyfra 1 = bity 0–2, cyfra 8 = bity 21–23 [G 27].

### 1.2. ZAM-2 / XYZ (36-bitowe)

- „Komórka” pamięci = słowo długie = 36 bitów (pozycje 0–35, pozycja 0 = znak); połówka = słowo krótkie = 18 bitów (pozycje 0–17 i 18–35) [C1 15, 19; XYZ 11].
- Słowo długie może być liczbą ułamkową lub słowem bulowskim; słowo krótkie rozkazem lub liczbą całkowitą [C1 15] („Słowo takie może przedstawiać sobą liczbę ułamkową lub słowo bulowskie ... słowo krótkie może przedstawiać rozkaz będący składnikiem programu lub liczbę całkowitą”).
- Znak: pozycja 0 (1 = minus). W XYZ/ZAM-2 liczba składa się ze **znaku i modułu** [XYZ 11] („Słowo /długie lub krótkie/ traktowane jako liczba składa się ze znaku liczby i modułu”).
- Gdy w jednym słowie długim leżą dwie liczby całkowite, znak drugiej jest na pozycji 18 [XYZ 11].
- Akumulator i mnożnik mają po 36 pozycji (35 modułu + znak), akumulator dodatkowo pozycję nadmiaru; 35 bitów to w przybliżeniu liczba dziesięciocyfrowa [F2 17].

| | ZAM-41 | ZAM-2 / XYZ |
|---|---|---|
| słowo | 24 bity | 36 bitów (komórka), 18 bitów (połówka) |
| całkowita | 1 słowo (24 b), 23 bity modułu | 1/2 komórki (18 b), 17 bitów modułu |
| ułamkowa | 2 słowa (48 b), zmiennoprzecinkowa | 1 komórka (36 b), stałoprzecinkowa ze skalą |
| słowo bulowskie/oktalne | 24 b (krótkie), 48 b (długie) | 18 b (krótkie), 36 b (długie) |
| kod znaku | znak-moduł | znak-moduł |

---

## 2. Liczby całkowite

### 2.1. Zapis

**ZAM-41.** G [G 22] („Liczba całkowita - jest to ciąg cyfr dziesiętnych. Ciąg powinien zawierać co najmniej jedną cyfrę. Zakres liczby: od 0 do 8 388 607 włącznie tj. od 0 do 2^23 - 1”) [pewne].

- Opcjonalny znak `+` lub `-`. Znak minus tworzy liczbę ujemną, brak znaku lub plus liczbę dodatnią [G 22].
- Spacje w zapisie są nieistotne (`8 388 607`), zera wiodące są dozwolone (`+ 025` = 25, `00000000025`) [G 22].
- Dozwolone są `-0` (zero ujemne) i `-8 388 607` [G 23].
- Błędne: `25.` i `.123` (kropka), `2,5` (przecinek), `8 388 608` i `-8 388 608` (poza zakresem) [G 23].
- Liczba ze znakiem nie jest „stałą” w sensie wyrażenia pierwotnego: `-2` to wyrażenie arytmetyczne, pierwotne jest `(-2)` [G 47].
- SB podaje dla całkowitych „nie może zawierać więcej niż siedem cyfr”, błędne `98427381`, błędne spacje w liczbie i między znakiem a cyframi (`42 738`, `- 42381`) [SB 13–14]. Siedem cyfr dopuszcza np. `9999999` > 8 388 607, więc SB jest tu uproszczone [wniosek]; G jest dokładniejsze.
- **Spacja w danych.** G mówi o spacjach nieistotnych „w zdaniach”. W danych `CZYTAJ` spacja jest separatorem i „nie może wystąpić między cyframi liczby ani też między znakiem i liczbą” [G 130]. Z SB wynika to samo [SB 14].

**ZAM-2.** „Ciąg co najwyżej pięciu cyfr dziesiętnych”; ujemne ze znakiem `-`, dodatnie z opcjonalnym `+` [C1 32; W2 97]. Błędne `987654` (6 cyfr) i `345.` [C1 32] [pewne].

**M22.** Całkowita bez przecinka (`+2 -328 0 002 1970`); w zapisie nie wolno spacji (`10 000` to dwie liczby 10 i 0) [M22 11].

### 2.2. Reprezentacja

**ZAM-41: znak-moduł, nie uzupełnienie do dwóch.**

> „Jeżeli liczba jest ujemna to bit zerowy słowa przyjmuje wartość 1. Jeżeli liczba jest dodatnia to bit zerowy słowa przyjmuje wartość 0. Wartość bezwzględna liczby przeliczana jest na postać binarną i umieszczana tak, aby pozycja jedności przypadła na 23 pozycję słowa.” [G 27]

- Potwierdzenie JL: −21 = bit 0 równy 1, potem same zera i `10101` na bitach 19–23 [JL 24]. KO: znak + wartość bezwzględna 23-bitowa, zakres −8388607 ≤ x ≤ 8388607 [KO 61] [pewne].
- Zero ma dwie postacie: `00000000` (+0) i `40000000` (−0). G: `0 ≡ +0`, `400.000.00 ≡ −0` [G 27].
- Rys. 2 w G pokazuje liczbę +11 jako: bit 0 = 0, bity 1–19 = 0, bity 20–23 = `1011` [G 30].

**ZAM-2: znak-moduł, 18 bitów.**

- „Na zapisanie liczby całkowitej w maszynie wykorzystujemy tylko połowę słowa, tzn. 18 pozycji dwójkowych. ... Pierwsza z osiemnastu pozycji ... służy do zapisania znaku liczby. Ostatnia cyfra znacząca w rozwinięciu dwójkowym danej liczby jest zapisana w ostatniej z rozpatrywanych 18 pozycji.” [C1 21] [pewne].
- Przy działaniach maszyna traktuje liczbę całkowitą jak słowo 36-pozycyjne, w którym pozycje 18–35 zawierają zera (liczba 39 → `000000000000100111 | 000000000000000000`) [C1 21].
- Dziesiętny obraz (pojęciowy, „wyobrazić sobie możemy”): znak + 5 cyfr dziesiętnych, najmniej znacząca cyfra na końcu [C1 18].

### 2.3. Przekroczenie zakresu

- **ZAM-41.** Przy działaniach na całkowitych wyniki pośrednie i końcowy muszą mieścić się w zakresie liczby całkowitej; przekroczenie ustawia **wskaźnik nadmiaru stałoprzecinkowego** (stan TAK), a wartość wyrażenia jest „błędna” [G 58] (pkt 5a), [G 103]. Jaką wartość daje SAKO, G nie mówi. Rozkazy stałoprzecinkowe maszyny obcinają wynik od strony najstarszych bitów modułu i zostawiają znak [KO 72; zam-41/rozkazy.md §1.1] [pewne dla rozkazu], więc [wniosek]: |wynik| mod 2^23 ze znakiem wyniku dokładnego (8 388 607 + 2 = +1). Patrz sekcja 7 i PO 1.2.
- **ZAM-2.** „Jeśli w wyniku pewnych działań powstanie w maszynie liczba całkowita nie mieszcząca się w komórce pamięci /jest nią każda liczba, większa od 131 071/, powstaje nadmiar z wszystkimi jego konsekwencjami.” [C1 32; W2 98]; 131 071 = 2^17 − 1 [C1 21] [pewne].
- Zakres literału: 5 cyfr dziesiętnych (≤ 99999), ale zakres wartości 17 bitów (≤ 131071) [C1 32] [wniosek: literały większe niż 99999 są poza formą, ale wynik działania może sięgnąć do 131071].

---

## 3. Liczby ułamkowe

### 3.1. ZAM-41: zmiennoprzecinkowe

#### 3.1.1. Zapis

Definicja: stała w jednej z trzech postaci [G 24] [pewne]:

1. liczba ułamkowa zwykła: ciąg cyfr dziesiętnych zawierający **dokładnie jedną kropkę** i przynajmniej jedną cyfrę;
2. zwykła z wykładnikiem dziesiętnym;
3. całkowita z wykładnikiem dziesiętnym.

„Wykładnik dziesiętny zaczyna się od litery E, po której musi występować dodatnia lub ujemna liczba całkowita.” Znak przed liczbą jest opcjonalny [G 24].

Poprawne (z G [G 25]): `+0.` `-0.` `19876.01` `.1234` `-.123 E-2` (= −0.00123) `7.0E+0` `+7.0E3` `7.0E+3` `7.0E+003` `7E+3` (ostatnie cztery = 7000.).
Błędne [G 25]: `1` (brak kropki, to całkowita), `3,14`, `1.2 E 125` (poza zakresem), `.1 E-100` (poza zakresem, a nie zero), `.E2` (brak cyfr przed E), `+1.E` (brak liczby po E).

Wykładnik `E` może mieć znak lub nie (`+7.0E3`, `7E+3`), spacje przy `E` są dopuszczalne (`-.123 E-2`) [G 25]. SB dopuszcza też `+2.18E 4` [SB 13] [pewne].

**Rozbieżność JL a G co do kropki.** JL w paragrafie „Liczba ułamkowa” wymienia wśród przykładów m.in. `551`, `+ 62`, `62`, `0` (bez kropki) [JL 73], a jednocześnie mówi, że kropkę „należy bezwzględnie umieszczać, w przypadku istnienia części ułamkowej”. G [G 25] i SB [SB 13] twierdzą, że brak kropki oznacza liczbę całkowitą. [sprzeczność] JL 73 z G 25: wyrażenie `62` jest w G całkowite, w JL pokazane na liście ułamkowych (prawdopodobnie jako dopuszczalne dane dla zmiennej ułamkowej; porównaj niżej konwersję w `CZYTAJ`, [G 129]).

**Dane `CZYTAJ`.** „Jeżeli zmienna (lub blok) jest całkowita, to liczba(liczby) musi być całkowita, jeżeli zmienna (blok) jest ułamkowa to liczba (liczby) może być ułamkowa lub całkowita. Liczba całkowita jest wtedy sprowadzona do postaci ułamkowej.” [G 129] [pewne].

#### 3.1.2. Zakres, normalizacja, dokładność

- „Liczba ułamkowa może przyjmować wartości z zakresu od 2^-256 do (1-2^-38) × 2^255 włącznie lub wartość 0 ułamkowe. W przybliżeniu jest to zakres od 0.8636 E-77 do 0.5789 E 77” [G 24] [pewne].
- Postać `m × 2^c`, gdzie **1/2 ≤ |m| < 1** i **0 ≤ |c| < 256** (translator sprowadza stałą do tej postaci) [G 28]. JL: „0,5 ≤ m < 1, −255 ≤ s ≤ 255” [JL 25]. KO: „liczba znormalizowana: 1/2 ≤ am_u < 1 lub am_u = +0 i am_w = −255” [KO 72].
- Mantysa: **38 bitów** (bity 1–23 pierwszego słowa i bity 1–15 drugiego), ułamek binarny, najstarszy bit to pierwszy bit po przecinku [G 28; KO 62] (KO: „WARTOŚĆ BEZWZGLĘDNA UŁAMKA = x · 2^-38”). Dokładność 2^-38 ≈ 4·10^-12 [KO 62] (to jest ok. 11–12 cyfr dziesiętnych, [wniosek]).
- Cecha (wykładnik): 8 bitów modułu (bity 16–23 drugiego słowa) + osobny bit znaku wykładnika (bit 0 drugiego słowa, 1 = minus) [G 29; KO 62 (bity 24, 40–47)] [pewne]. Wartość: z = 2^w · u [KO 63].
- Zakres wg KO: „2·10^-77 ≈ 2^-255 (1−2^-38) ≤ |z| ≤ 2^255 (1−2^-38) ≈ 5·10^76” [KO 63]. G podaje dolną granicę 2^-256. [sprzeczność] drobna: 2^-256 ≈ 8.6·10^-78 (G) kontra ≈2·10^-77 (KO). Z normalizacji (m ≥ 1/2, c ≥ −255) wynika 2^-256 jako najmniejsza znormalizowana dodatnia [wniosek], więc G jest spójne z formatem, a KO podaje wzór przybliżony lub inną konwencję.
- Zero: pierwsze słowo same zera, w drugim słowie liczba całkowita −255, czyli bit 0 = 1 i bity 16–23 = `11111111` [G 29, rys. 5]. Słowami oktalnymi: `0000.0000.4000.0377` (wniosek z rys. 5, [wniosek]; bity 14–23 rys. 5: `0011111111`).
- Niedomiar: wynik o module < 2^-256 i ≠ 0 [G 253].

#### 3.1.3. Rysunki formatów (G, PDF 30–31)

Rys. 1 [G 30]: słowo krótkie 24 bity, tu `101 100 011 010 001 000 111 110` = oktalnie `54321076` (cyfra 1 = bity 0–2, cyfra 8 = bity 21–23).

```
bity:   0 1 2 | 3 4 5 | 6 7 8 | 9 10 11 | 12 13 14 | 15 16 17 | 18 19 20 | 21 22 23
        1 0 1 | 1 0 0 | 0 1 1 | 0  1  0 | 0  0  1  | 0  0  0  | 1  1  1  | 1  1  0
oktal:    5       4       3        2         1          0          7          6
```

Rys. 2 [G 30]: liczba całkowita +11 w słowie: bit 0 = 0 (znak +), bity 1–23 = wartość bezwzględna (11 = `...01011`, jedność na bicie 23).

```
bity:   0 | 1 ... 19 | 20 21 22 23
        0 | 0 ... 0  |  1  0  1  1
```

Rys. 3 [G 30]: słowo długie = dwa słowa krótkie. Cyfry oktalne 1–8 w pierwszym słowie, 9–16 w drugim; 9. cyfra to bity 0–2 drugiego słowa (ciągle 24–26), 16. cyfra to bity 21–23 drugiego słowa (ciągle 45–47).

Rys. 4 [G 31]: liczba 0,1 jako słowo długie. Według tekstu G [G 29]: `0.1 = 3146.3146.5.46314.03` oktalnie. Rozbiór (zweryfikowany obliczeniem w tej pracy, [wniosek]): 0.1 = 0.8 × 2^-3, czyli m = 0.8 = `0.1100 1100 1100 ...` binarnie, c = −3.

```
słowo 1:  bit 0 = znak m
          bity 1-23   = s1..s23 mantysy (11001100110011001100110)
          oktalnie 3146.3146 (bity 0..23 = 0 1100 1100 1100 1100 1100 110)
słowo 2:  bit 0 = znak c (1 = minus)
          bity 1-15   = s24..s38 mantysy
          bity 16-23  = |c| = 00000011 (3)
          oktalnie 5463.1403 (zapis G: "5.46314.03" po usunięciu kropek)
```

**Uwaga o rysunku 4 w druku.** Obraz strony [G 31] rysuje bity 0–4 pierwszego słowa jako `1 1 1 0 0` z podpisem „znak m(−)”, a znak c też „(−)”, przy tytule „0,1”. Jeśli m byłoby ujemne, pierwsze słowo byłoby `7146.3146` (bit 0 = 1), a nie `3146.3146` z tabeli przykładów [G 29]. [sprzeczność] rys. 4 z tabelą przykładów w G. Tekst i tabela (3146.3146, bit 0 = 0, c = −3, bit znaku c = 1) są spójne ze sobą i z arytmetyką, więc to rysunek zawiera pomyłkę (rysuje −0,1 albo błędnie podpisany znak) [wniosek]. Podpis „mniej znacząca część m (14531400)” na rysunku nie zgadza się z żadnym odczytem bitów 1–15 drugiego słowa (`011001100110011`, oktalnie `5463.14xx`) [wniosek]; nie rozstrzygnięto, co oznacza.

Rys. 5 [G 31]: zero ułamkowe `+0.`: pierwsze słowo same zera; drugie słowo: bit 0 = 1, bit 1–2 = 0, bity 14–15 = 0, bity 16–23 = `11111111`.

Zgodność z tabelą G [G 29] (oktalnie, długie słowo ↔ liczba): `2000.0000.0000.0000` = 0.5 (m = 0.5, c = 0); `6000.0000.0000.0000` = −0.5; `2000.0000.0000.0002` = 2. (0.5 · 2^2); `2000.0000.4000.0002` = 0.125 (m = 0.5, c = −2: bit znaku c = 1, `|c|` = 2) [pewne; zweryfikowane obliczeniem]; `3146.3146.5.46314.03` = 0.1.

#### 3.1.4. Kodowanie i zaokrąglanie stałej

Źródła nie podają, czy mantysa dziesiętnej stałej jest **obcinana czy zaokrąglana** do 38 bitów. Przykład 0.1 nie rozstrzyga, bo bit 39 mantysy jest zerem (wzorzec `1100` powtarza się, bit 39 = 0) [wniosek].

### 3.2. ZAM-2: stałoprzecinkowe ze skalą

#### 3.2.1. Zapis literału

- „Ciąg, złożony z co najwyżej dziesięciu cyfr dziesiętnych oraz kropki, która może być umieszczona na początku, na końcu lub też pośrodku liczby.” Przykłady: `45.678` `.007` `-2345.` `+2.7182818284` `123456789.1` [C1 30] [pewne].
- Błędne: `3.1415926536` (11 cyfr), `-34,56` (przecinek) [C1 30; W2 96].
- Nie ma zapisu wykładniczego `E` w opisie liczb C1/W2 [wniosek z braku w C1 30, W2 95].

#### 3.2.2. Skala dziesiętna i binarna

Komórka dziesiętnie: znak + 11 pozycji (0–10), z których jedna zajmuje kropka; „Numer pozycji, w której jest wpisana kropka, nosi nazwę skali dziesiętnej liczby” [C1 17]. Przykład: `-0027.5348` ma kropkę na pozycji 4, skala 4; skala 0 to `.7895`; skala 10 to `0003132845.` [C1 17–18].

Binarnie: pozycja 0 = znak; część całkowita i ułamkowa to dwie kolejne części; „Numer pozycji, w której znajduje się ostatnia cyfra części całkowitej nazywamy skalą binarną” [C1 19]. Skala 0 = część ułamkowa zaczyna się od pozycji 1 [C1 20].

Tabela przyporządkowania [C1 20; W2 96]:

| skala dziesiętna N | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| skala binarna k | 0 | 4 | 7 | 10 | 14 | 17 | 20 | 24 | 27 | 30 | 35 |
| zakres `\|x\| < a_N = 2^k` | 1 | 16 | 128 | 1024 | 16384 | 131072 | 1048576 | 16777216 | 134217728 | 1073741824 | 34359738368 |
| rozdzielczość `2^-(35-k)` [wniosek] | 2,9·10^-11 | 4,7·10^-10 | 3,7·10^-9 | 3,0·10^-8 | 4,8·10^-7 | 3,8·10^-6 | 3,1·10^-5 | 4,9·10^-4 | 3,9·10^-3 | 3,1·10^-2 | 1 |

Zapisy `a_N` w druku mają błędy: C1 ma `15384` zamiast 16384 dla N = 4 [C1 31], W2 ma `34359 748368` zamiast 34359738368 dla N = 10 [W2 96]; wartości poprawne wynikają z 2^k [pewne].

W2: „a_N przedstawia najmniejszą liczbę o postaci 2^k, która jest większa od 10^N. Wyjątkiem jest tutaj a_10, które reprezentuje największą liczbę, którą można zapisać w pamięci maszyny, zwiększoną o 1.” [W2 96].

**Pisownia.** Tekst C1 podaje przykład `USTAW BINARNIE SKALE : 12` i `SKALA BINARNA PARAMETROW 8` [C1 20], a notatki C1 i Dodatek C G pisują `USTAW SKALE BINARNIE` [cz1_b.md; G 326]. Zakładamy, że to ten sam rozkaz zapisany w dwóch szykach słów [wniosek]; który zwrot rozpoznawał translator ZAM-2, źródła nie rozstrzygają [sprzeczność pisowni].

Zasady skali [C1 30–32; W2 96–97; pewne]:

- Skala jest **własnością programu, nie liczby**: „Skala binarna nie jest zaznaczona w maszynie przy zapisie liczb ułamkowych, lecz uwzględniana jest przez odpowiedni sposób wykonywania działań na tych liczbach.” [C1 20]. Wartość słowa to więc `±M / 2^(35−k)`, gdzie M jest 35-bitowym modułem [wniosek].
- Liczba w skali N zajmuje N cyfr przed kropką i 10−N po kropce [C1 30].
- Przekroczenie `a_N` przy wprowadzaniu: „następuje błędne wprowadzenie liczby do pamięci maszyny” [C1 31].
- Liczbę całkowitą o ≤ 10 cyfrach „można zapisać jako ułamkową”; „musi być ona wpisana ... w skali dziesiętnej, zgodnej z wyżej podaną tabelką” [C1 31].

#### 3.2.3. Deklaracje i rozkazy skali

Notatki (nie pełne opracowanie) zgodne z W2 [W2 122]:

| zdanie | znaczenie | zakres n |
|---|---|---|
| `SKALA DZIESIETNA PARAMETROW n` | skala, w której wprowadzane są **liczby jawne** w tekście programu (dalsze zdania, do nowej deklaracji) | 0–10 [W2 122] |
| `SKALA BINARNA PARAMETROW n` | j.w., skala binarna | 0–35 [W2 122] |
| `USTAW SKALE DZIESIETNIE : I` | skala dziesiętna **wyników działań** i zmiennych ułamkowych od tego miejsca w kolejności **wykonania**, aż do kolejnego | I: zmienna całkowita lub liczba 0–10 [cz1_b.md; wyd2_05_rozkazy.md] |
| `USTAW SKALE BINARNIE : I` | j.w., binarnie | 0–35 [cz1_b.md] |
| `ZWIEKSZ SKALE DZIESIETNIE O I : lista` / `ZWIEKSZ SKALE BINARNIE O I : lista` | zmienia skalę wymienionych zmiennych (przesuwa kropkę) | I: −10..+10 / −35..+35 [cz1_b.md] |

- Wymóg: „W każdym programie pojawienie się liczb ułamkowych musi być poprzedzone deklaracją dotyczącą skali parametrów” [W2 122]; wykonanie rozkazów ze zmiennymi ułamkowymi musi być poprzedzone `USTAW SKALE ...` [wyd2_05_rozkazy.md].
- Skala `USTAW SKALE` zachowuje znaczenie w podprogramach i między rozdziałami [wyd2_05_rozkazy.md] [jedno źródło, notatki].
- „Obliczanie wartości wyrażeń arytmetycznych oraz wczytywanie liczb rozkazem CZYTAJ przed ustawieniem skali prowadzi z zasady do błędnych wyników.” [C1 31; W2 97].
- Skala wartości wyrażenia: „Jeśli wartość wyrażenia jest liczbą ułamkową, to jest ona obliczana zgodnie z ostatnio wykonanym rozkazem USTAW SKALE ... Wszystkie stałe lub zmienne ułamkowe, występujące w wyrażeniu, muszą być wprowadzone, wczytane lub obliczone w tej samej skali” [W2 108].
- Funkcja `SKL(.)` zwraca „liczbę całkowitą, będącą aktualnie przyjętą skalę binarną” [W2 104].
- `ZWIEKSZ SKALE`: zmiana na mniejszą (I < 0) → nadmiar i utrata najbardziej znaczących cyfr; zmiana na większą → utrata najmniej znaczących cyfr, wartości „odpowiednio zaokrąglone”. Przykład: `A = +0032.856280` (kropka na pozycji 4) i `ZWIEKSZ SKALE DZIESIETNIE O -3 : A` → nadmiar [W2 142–143].
- Zaokrąglanie przy zmianie skali na większą jest tu jedynym miejscem, gdzie W2/C1 mówią wprost o zaokrągleniu wyniku w arytmetyce ułamkowej; zaokrąglanie w mnożeniu/dzieleniu nie jest opisane [wniosek: niedookreślone].

---

## 4. Liczby oktalne i słowa bulowskie/logiczne (tylko reprezentacja)

### 4.1. ZAM-41: liczby oktalne

G [G 26] („Liczby oktalne służą do definiowania ciągów zero-jedynkowych 24 lub 48 bitowych”).

**Krótka** (24 bity): ciąg 1–8 cyfr oktalnych 0–7, rozdzielanych dowolnie kropkami (nie przed pierwszą i nie po ostatniej cyfrze; kropki są pomijane). Translator uzupełnia z przodu zerami do ośmiu cyfr; każda cyfra → 3 bity (000…111) [G 26–27] [pewne]. Bez znaku: „Znaku przy liczbach oktalnych nie ma!” [JL 26].
Przykłady [G 27]: `37.1.2` = `000 000 000 000 011 111 001 010`; `4.000 000 0` = `100 000 000 000 000 000 000 000`. Błędne: `37.12.` (kropka na końcu), `123456701` (9 cyfr, to już długa), `1234581` (cyfra 8).
Tożsamości G [G 27]: `0.7` ≡ `+7`; `0` ≡ `+0`; `400.000.00` ≡ `-0`.

**Długa** (48 bitów): 9–16 cyfr, kropki dowolnie wewnątrz, uzupełnianie z przodu zerami do 16 [G 28]. Przykłady poprawne `123456701`, `76.54.32.10.12.34.56.70`; błędne `12345670` (8 cyfr), `123456789` (cyfry 8 i 9) [G 29].
Tożsamości: `2000.0000.0000.0000` = 0.5 itd. (patrz 3.1.3).

Oktalna w danych tablicy: w `TABLICA OKTALNA` krótka liczba w tablicy ułamkowej jest uzupełniana zerami **na końcu** do słowa długiego: `77.00.77` → `00.77.00.77.0000.0000` [G 76–78]; w tablicy całkowitej dozwolone tylko krótkie [G 76–78]. Stałe oktalne nie mogą występować w wyrażeniach arytmetycznych [G 47, 63].

### 4.2. ZAM-41: wartości logiczne

Wartością wyrażenia logicznego jest „ciąg 24 bitów - słowo krótkie lub ciąg 48 bitów - słowo długie”; typ całkowity ↔ 24 bity, ułamkowy ↔ 48 bitów [G 140]. Typ zmiennej prostej zależy od `CALKOWITE`, a wartość to ostatnio przypisany ciąg bitów [G 141]. Przypisanie `a [ b` rozszerza słowo krótkie do długiego (druga połowa zera) lub bierze starszą połowę wyniku długiego [G 150–151]: `A [ 77.77` daje `00.00.77.77.00.00.00.00`, `I. [ 12345670.2` daje `00.00.00.01` [G 150–151].

### 4.3. ZAM-2: słowa bulowskie

- Słowo bulowskie to ciąg 36 (długie) lub 18 (krótkie) bitów [C1 33; W2 98].
- Zapis oktalny: długie = 12 cyfr 0–7 (dowolnie rozdzielane kropkami), krótkie = 6 cyfr; kropka nie na początku i nie na końcu [C1 33; W2 98]. Przykłady: `123.456.701.234`, `777000174000`, `012345.670123`, `137.237`, `7773.41`, `566331` [C1 33].
- „Każda liczba może być traktowana jako słowo bulowskie i odwrotnie.” [W2 110].
- Oktalnie 3 bity na cyfrę: `001011000010110111011000100010101110` ma postać `130267304256` [C1 26].

---

## 5. Typy zmiennych (w zakresie wpływu na arytmetykę)

- **Domyślnie ułamkowe**; całkowite tylko zmienne wymienione w `CALKOWITE` [G 33; C1/W2 107].
- ZAM-41: zmienna prosta całkowita = 1 słowo, ułamkowa = 2 słowa [G 33; JL 74]. Blok: elementy całkowite 1 słowo, ułamkowe 2 słowa [G 66–71].
- `CALKOWITE` obejmuje zmienne proste, nazwy bloków i tablic, funkcje z `( )` (nazwy niezadeklarowane są ułamkowe, poza funkcjami języka). Zdanie nie rezerwuje pamięci. Późniejsza zmiana typu nie przelicza wartości [G 64–65].
- Typ elementu bloku i tablicy to typ bloku (blok jednorodny: wyłącznie całkowite albo wyłącznie ułamkowe) [JL 74].
- Typ funkcji języka: stały dla danej funkcji, nie z deklaracji (np. `ENT`, `MOD`, `DIV` całkowite; `SIN`, `PWK` ułamkowe) [G 40–41; G 303–304].
- ZAM-2: te same reguły: zmienna lub funkcja jest całkowita „wtedy i tylko wtedy, gdy jest wymieniona w deklaracji CAŁKOWITE” [W2 107]; deklaracja traci ważność przy przejściu między rozdziałami i podprogramami [cz1_b.md, notatki].
- M22: typ zależy od **pierwszej litery nazwy**: całkowite `G H I J K L M N O P R`, rzeczywiste `A B C D E S T U V W X Y Z` (lista kontrolna) [M22 46].

---

## 6. Typ wyniku, konwersje, zaokrąglanie

### 6.1. Typ wyniku działań

Wspólna reguła obu dialektów [G 48–58; W2 107–108; pewne]:

| działanie | argumenty | wynik |
|---|---|---|
| `+`, `-`, `◊`, `*` (potęga) | oba całkowite | całkowity |
| `+`, `-`, `◊`, `*` | co najmniej jeden ułamkowy | ułamkowy |
| `/` | dowolne | **zawsze ułamkowy** |
| `-A`, `+A`, `(A)` | A | typ A |

Cytat G [G 58]: „Wynik dzielenia jest zawsze typu ułamkowego, a dla pozostałych działań wynik jest całkowity tylko, gdy oba argumenty są całkowite.” `4/2` = 2.0 [G 54].

W2 [W2 108]: wyrażenie jest całkowite tylko wtedy, gdy wszystkie liczby ułamkowe, zmienne ułamkowe, znaki dzielenia i funkcje ułamkowe są „pod znakami funkcji o wartościach całkowitych” (np. pod `ENT`).

**Potęga.** G [G 49–50]: „Należy zauważyć, że potęga jest określoną, gdy jednocześnie podstawa i wykładnik są zerami i wartością jest odpowiednio ułamkowa lub całkowita jedynka. Dla wykładnika ułamkowego (niezależnie od wartości wykładnika) działanie potęgowania ma sens tylko dla podstawy większej od zera.”

| podstawa p1 \ wykładnik | p2 > 0 | p2 < 0 (całkowity) | p2 = 0 |
|---|---|---|---|
| całkowita (p2 całk.) | p1 · p1 · ... (p2 razy) | nieokreślony | 1 |
| ułamkowa (p2 całk.) | iloczyn p2 razy | nieokreślony | 1. |

- Wykładnik całkowity ujemny jest błędny: `A * (-3)` [G 51]; wykładnik ułamkowy ujemny dopuszczony: `A * (-3.)` przy A > 0 [G 50].
- Podstawa ujemna dozwolona przy wykładniku całkowitym: `(-7.) * I`; błędna przy ułamkowym: `(-7.2) * B` [G 50–51].
- Potęga jest łączna lewostronnie: `A * B * 2` = `(A^B)^2` [G 49–50, 52].
- **ZAM-2** [W2 108]: `A*B` ma sens tylko dla `B ≥ 0` (przy całkowitych); „W przypadku, gdy A = 0 i B = 0 maszyna sygnalizuje błąd; podobnie, gdy B jest ułamkowe i A ≤ 0, maszyna sygnalizuje błąd.” [pewne]. W ZAM-41 `0^0 = 1` (patrz wyżej), więc to jest **różnica dialektów** [sprzeczność ZAM-2 W2 108 ↔ ZAM-41 G 50].

Dzielenie całkowitoliczbowe: funkcje `DIV(X,Y)` (część całkowita ilorazu) i `MOD(X,Y)` (reszta), oba tylko dla całkowitych [G 303; W2 104].

### 6.2. Priorytety (krótko; szczegóły w rozdz. 04)

G: potęga > mnożenie > dzielenie > odejmowanie > dodawanie, łączność lewostronna; `A ◊ B/C ◊ D` = `(A◊B)/(C◊D)`; `7 - 3 + 8 - 4` = `(7-3)+(8-4)` [G 51–58]. W2 [W2 107] także rozdziela moce: `*`, `x`, `/`, `-`, `+`. Znaki jednoargumentowe tylko na początku wyrażenia lub w nawiasie [G 53–57; W2 106].

### 6.3. Konwersje przy przypisaniu `a = b`

ZAM-41, tabela [G 61]:

| typ a \ typ b | całkowite | ułamkowe |
|---|---|---|
| całkowite | przypisane bez zmian | zamiana liczby ułamkowej na całkowitą |
| ułamkowe | zamiana liczby całkowitej na ułamkową | przypisanie bez zmian |

> „Przy zamianie liczby całkowitej na ułamkową następuje zamiana postaci w jakiej są przedstawiane liczby w pamięci maszyny bez zmian wartości.
> Przy zamianie liczby ułamkowej na całkowitą następuje najpierw zaokrąglenie do całości, a następnie pominięcie części ułamkowej i przekształcenie wyniku na postać właściwą dla liczb całkowitych. Ponieważ zakres liczby całkowitej jest mniejszy od zakresu liczby ułamkowej to w trakcie zamiany typów z ułamkowego na całkowity może nastąpić przekroczenie zakresu. W takim przypadku wartość jaką otrzyma zmienna a będzie błędna i ustawiony zostanie w stan równy „TAK” tzw. wskaźnik nadmiaru stałoprzecinkowego.” [G 62] [pewne]

Przykłady G [G 62]: `A = 7.6`, `I = A` → I = 8; `I = 7.5` → I = 8; `A = I + 1` (I = 8) → A = 9; `I1=10 * 8./10 * 6.` (wyrażenie ułamkowe, wynik zamieniany na całkowity) [G 62].

- Zaokrąglenie jest „do całości” („najpierw zaokrąglenie”). Z `7.5 → 8` wynika **połówka w górę** dla dodatnich [G 62]. Zachowanie dla ujemnych (`−7.5`, `−7.6`) nie jest opisane; natura zaokrąglenia (do najbliższej całości, symetrycznie względem zera czy w kierunku +∞) pozostaje [wniosek] niedookreślona.
- W2 [W2 137]: „Jeśli zmienna A jest całkowita, zaś wyrażenie B jest ułamkowe, wówczas zmiennej A nadaje się wartość wyrażenia B, zaokrągloną do liczby całkowitej.” oraz „Jeśli zmienna A jest ułamkowa, zaś wyrażenie B jest całkowite, wówczas zmiennej A nadaje się wartość B sprowadzoną do postaci ułamkowej, zgodnie z aktualnie ustaloną skalą.” [pewne]. Sposób zaokrąglenia nie jest podany.
- M22: „liczby te ulegną zaokrągleniu do najbliższej wartości całkowitej”; „Uwaga: zaokrąglenie do liczby całkowitej jest nieokreślone w przypadku liczb kończących się na połówkę. Np. nie można z góry przewidzieć czy 2,5 zostanie zaokrąglone do wartości 2 czy wartości 3.” [M22 18–19] [pewne].
  - **ZAM-41 (7.5 → 8) a M22 (połówka nieokreślona)**: różnica dialektów lub tylko brak deklaracji w M22; implementacja ZAM-41 ma trzymać się G.

### 6.4. `ENT` i inne konwersje w funkcjach

- `ENT(X)` [G 304]: „Typ funkcji: całkowita. Typ argumentu: ułamkowy ... wartością funkcji jest część całkowita liczby będącej wartością argumentu (**bez zaokrąglenia**)”. „w trakcie obliczania wartości funkcji może nastąpić przekroczenie zakresu liczb całkowitych. W tym przypadku będzie »zapalony« nadmiar a wartość funkcji będzie nieokreślona” [pewne].
- Zachowanie `ENT` dla liczb ujemnych nie jest opisane w G. KO definiuje dla operacji maszynowych „część całkowitą liczby ujemnej y” jako najmniejszą całkowitą nie mniejszą od y, czyli obcięcie ku zeru [KO 72]. To definicja dla opisu rozkazów, nie dla `ENT` [wniosek].
- ZAM-2: `ENT(X)` – „część całkowita liczby X, w sensie SAKO” [W2 104].
- `SGN(X,Y)` = |X|·sgn Y, typ jak pierwszy argument [G 304].
- `ABS(X)` – typ jak argument [G 304].
- `MOD`, `DIV`: argumenty całkowite, wynik całkowity; dla Y = 0 „zapalany” jest wskaźnik nadmiaru, wartość równa zero [G 303].
- `PWK`, `SIN` itd. zwracają ułamkowe [G 40–41].

---

## 7. Nadmiar, niedomiar, dzielenie przez zero

### 7.1. Nadmiar stałoprzecinkowy (całkowite) i `GDY BYL NADMIAR`

G [G 103]: wskaźnik nadmiaru stałoprzecinkowego, przed startem programu zawsze NIE, ustawiany w stan TAK:

1. przy obliczaniu wyrażenia arytmetycznego całkowitego, gdy wynik końcowy **lub pośredni** przekroczył zakres stałych całkowitych;
2. przy zamianie ułamkowej na całkowitą z przekroczeniem zakresu;
3. przy obliczaniu niektórych funkcji języka (`MOD`/`DIV` z zerem, `ENT`, itd.; Dodatek B).

Zdanie `GDY BYL NADMIAR : e1, INACZEJ e2`: „jeżeli wskaźnik jest ustawiony w stan TAK, to ustawia się go w stan NIE i wykonywane jest przejście do zdania o etykiecie e1. Jeżeli wskaźnik ... jest ustawiony w stan NIE to zdanie e2 zostanie wykonane jako następne.” „Jeżeli wskaźnik nadmiaru jest ustawiony w stan TAK, to ponowne przekroczenie zakresu nie powoduje zmiany stanu wskaźnika. Ustawienie wskaźnika w stan NIE jest możliwe tylko przy pomocy zdania GDY BYL NADMIAR.” [G 103] [pewne].
Przykład: `GDY BYL NADMIAR: NASTEPNY, INACZEJ NASTEPNY` zeruje wskaźnik bez zmiany biegu programu [G 104].
Przykład [G 104]: po `A = B + C`, `B = B [?] C`, `C = A/B + A` wystarczy nadmiar w którymkolwiek z trzech zdań, by po `GDY BYL NADMIAR: 1, INACZEJ 3` wykonało się zdanie 1.

**Wartość po nadmiarze całkowitym** jest „błędna” [G 58, 62]; reguły nie podano [wniosek: niedookreślone].

Wydruk: `DRUKUJ (5) : 8000 000 + 7000 000` ustawi nadmiar, „a drukowany wynik będzie błędny” [G 113].

**ZAM-2** [C1 32; W2 98, 135]: nadmiar (liczba poza zakresem skali, więcej cyfr przed kropką niż pozwala skala, liczba całkowita > 131071) wpisuje 1 do rejestru WSKAŹNIK NADMIARU; rozkaz `GDY BYŁ NADMIAR : α, INACZEJ β` skacze do α, gdy wskaźnik = 1, i „równocześnie” zeruje wskaźnik [W2 135]. Wartość zapisanej liczby jest „błędna” [C1 31–32].
Różnica brzmienia: w ZAM-2 nadmiar dotyczy **też** liczb ułamkowych (przekroczenie `a_N`); w ZAM-41 ułamkowe mają osobny mechanizm (7.2) [wniosek z porównania G 58–59 i C1 31–32].

### 7.2. Nadmiar zmiennoprzecinkowy i `NIWELUJ NADMIARY` (ZAM-41)

G [G 58–59]: „Przy działaniach na liczbach ułamkowych zakres pośrednich wyników jest taki sam jak dla stałej ułamkowej. Pojawienie się nadmiaru może spowodować natychmiastowe zatrzymanie programu (patrz zdanie czołówki translatora: NIWELUJ NADMIARY).”

Zdanie czołówki `NIWELUJ NADMIARY [: {TAK | NIE}]` [G 253]; brak parametru oznacza TAK; **brak zdania w czołówce jest równoważny parametrowi NIE** [G 253]. Reguły:

- Nadmiar zmiennoprzecinkowy: |wynik| > (1−2^-38)·2^255. Niedomiar: wynik ≠ 0 i |wynik| < 2^-256 [G 253].
- `NIE` (domyślnie): nadmiar lub niedomiar jest błędem programu wynikowego i kończy jego pracę (spis błędów Dodatek H) [G 253]. Kody: `ZN` nadmiar zmiennoprzecinkowy („przyczyna zakończenia nr 77”), `ZP` podmiar, `ZU`, `ZZ` dzielenie przez zero ułamkowe [G 390].
- `TAK`: błąd nie jest sygnalizowany, wartości zastępowane: niedomiar → zero ułamkowe; nadmiar dodatni → +(1−2^-38)·2^255; nadmiar ujemny → −(1−2^-38)·2^255 [G 253] [pewne].
- SB opisuje to samo słowami: bez `NIWELUJ NADMIARY:TAK` maszyna zatrzymuje się; z nim „za duże liczby zastępuje największą liczbą, jaka mieści się w maszynie (z odpowiednim znakiem), a bardzo małe (np. 10^-100) zastępuje zerem” [SB 17].
- `NIWELUJ` **nie** dotyczy nadmiaru stałoprzecinkowego (całkowitego). Ten sygnalizuje wskaźnik i `GDY BYL NADMIAR` [wniosek z G 58–59: oba zjawiska opisane osobno].
- Nadmiar ułamkowy nie ustawia wskaźnika `GDY BYL NADMIAR` w G; ani G 103 (lista trzech przypadków), ani G 253 tego nie przewidują [wniosek].

Sprzętowo: rozkazy zmiennoprzecinkowe `DOZ`, `ODZ`, `MNZ`, `DZZ` przy |wykładnik wyniku| > 255 ustawiają licznik rozkazów na 4 (skok do rozkazu pod adresem PAO 4, domyślnie `STO 504`); `DZZ` z dzielnikiem 0 lub nieznormalizowanym ustawia 5 (`STO 505`) [KO 76–78, 231]. Mnożenie nieznormalizowanych daje zero [KO 78]. To opis maszyny, a nie języka. SAKO obsługuje to przez `NIWELUJ`/`ZN`/`ZZ` [wniosek].

### 7.3. Dzielenie przez zero

- G: „UWAGA! Niezależnie od typu dzielnika musi on być różny od zera.” Błędny przykład `A / B / 0.0` (dzielenie przez zero) [G 54]. Zachowanie nie jest tu opisane (zachowanie nieokreślone).
- Wykonanie: kod `ZZ` – „Wykonano dzielenie przez zero ułamkowe, przyczyna zakończenia programu jak dla ZN” [G 390] [pewne]. Ponieważ `/` daje zawsze wynik ułamkowy, każde dzielenie przez zero jest dzieleniem „ułamkowym” [wniosek].
- Czy `NIWELUJ NADMIARY: TAK` łagodzi dzielenie przez zero, nie jest powiedziane [wniosek: niedookreślone; G 253 wymienia tylko nadmiar i niedomiar].
- `DIV`/`MOD` całkowite z Y = 0: nadmiar (wskaźnik) i wartość zero [G 303].
- M22: dzielenie liczb zespolonych przez zero: tekst „Dzielenie przez zero” [M22 61–62], a w liście kontrolnej: „Czy nie występuje dzielenie przez zero?” [M22 48].
- ZAM-2: wyrażenie `A/B` przy B = 0 daje nadmiar [wniosek z mechanizmu nadmiaru stałoprzecinkowego, W2 108–109]; wprost źródło tego nie mówi.

---

## 8. Działania dwuprecyzyjne (ZAM-41, Dodatek B)

Funkcje do obliczeń na liczbach ułamkowych o większej dokładności niż zwykłe: `CZD`, `DRD`, `DOD`, `ODD`, `MND`, `DZD`, `ABD`, `IDK`, `IKD` [G 314]. `ABD` (wartość bezwzględna) jest wymieniona w liście G 314, ale nie ma jej w spisie funkcji ani opisu [G 314, 323–324] [jedno źródło].

### 8.1. Reprezentacja

> „Liczba dwuprecyzyjna posiada zakres taki sam jak zwykła liczba ułamkowa; zapisana jest w czterech kolejnych słowach maszyny (wykładnik binarny zajmuje ostatnie 8 bitów ostatniego słowa a znak wykładnika jest zapisany w zerowej pozycji tego słowa; znaki pierwszych trzech słów muszą być takie same i równe znakowi liczby.” [G 314] [pewne]
> „Liczba dwuprecyzyjna jest zapisana w pamięci operacyjnej z dokładnością 25 cyfr dziesiętnych (84 pozycje binarne mantysy).” [G 314]

Układ (zrekonstruowany z tych dwóch zdań, [wniosek], spójny z układem pojedynczej precyzji):

| słowo | bit 0 | bity 1–23 |
|---|---|---|
| 1 | znak liczby | mantysa, bity 1–23 (najstarsze) |
| 2 | znak liczby (równy) | mantysa, kolejne 23 bity |
| 3 | znak liczby (równy) | mantysa, kolejne 23 bity |
| 4 | znak wykładnika (1 = minus) | bity 1–15: najmłodsze 15 bitów mantysy; bity 16–23: moduł wykładnika |

Mantysa = 3 · 23 + 15 = **84 bity** (zgodne z G), wykładnik jak w pojedynczej precyzji (moduł 8 bitów, osobny znak), `|c| < 256`. Normalizacja mantysy do [1/2, 1) nie jest wprost opisana, ale wynika z „zakresu takiego samego jak zwykła liczba ułamkowa” [wniosek].

Przekazywanie argumentów: „muszą być podstawiane przez nazwę jako bloki ułamkowe dwuelementowe lub jako bloki całkowite czteroelementowe, lub też mogą być elementami większych bloków a adresy poszczególnych liczb mogą być wyliczane przy pomocy funkcji `ADR`” [G 314]. Każdą funkcję można podstawiać przez nazwę, nie wszystkie przez wartość (nie wszystkie mają wartość) [G 314].

### 8.2. Semantyka

| funkcja | typ | wywołanie | znaczenie |
|---|---|---|---|
| `CZD` | całkowita | `I = CZD (*A)`; `(*A) = CZD`; `I = CZD (*A) + CZD (*B)` | czyta liczbę dwuprecyzyjną z bieżącego wejścia symbolicznego do 4 słów bloku [G 315–316] |
| `DRD` | ułamkowa | `( ) = DRD(* A,I,J,K,S)` | drukuje liczbę z 4 pierwszych słów bloku [G 316–319] |
| `DOD` | ułamkowa | `(*A) = DOD (*B, *C)` lub `( ) = DOD (*B, *C, *A)` | A = B + C [G 320] |
| `ODD` | ułamkowa | `(*A) = ODD (*B, *C)` | A = B − C; „realizowana przy pomocy funkcji DOD” [G 320] |
| `MND` | ułamkowa | `(*A) = MND (*B, *C)` | A = B · C [G 321] |
| `DZD` | ułamkowa | `(*A) = DZD (*B, *C)` | A = B / C [G 321] |
| `IKD` | ułamkowa | `(*A) = IKD (B)` | oblicza wyrażenie ułamkowe B i zapisuje jako dwuprecyzyjną; „polega na wydłużeniu mantysy poprzez dopisanie zer na jej końcu” [G 321–322] |
| `IDK` | ułamkowa | `A = IDK (*A)` | wartość: liczba ułamkowa zwykła „przez odrzucenie jej mniej znaczącej części” [G 322] |

- `IDK` **obcina** mantysę (bez zaokrąglenia) [pewne wg G 322]: 84 → 38 bitów mantysy.
- Przy `DOD`, `ODD`, `MND`, `DZD` „może nastąpić przekroczenie zakresu, przewidzianego dla liczb ułamkowych, ze wszystkimi jego konsekwencjami (patrz CZOŁÓWKA TRANSLATORA NIWELUJ NADMIARY)” [G 315]. Błędy `ZP, ZN, ZU` mogą też pochodzić z funkcji `DZD`, `DOD` [G 390].
- Sposób zaokrąglania wyniku `DOD`/`MND`/`DZD` do 84 bitów nie jest opisany [wniosek: niedookreślone].

### 8.3. `CZD`: dane i kody powrotu

Dane mają postać liczby ułamkowej z programu; znaki liczby: `+ - . E` i cyfry; separatorem jest każdy inny znak (także spacja); między kolejnymi liczbami nie mogą być komentarze, tylko spacje i NL [G 315–316]. Wartość funkcji `n` [G 315]:

| n | znaczenie |
|---|---|
| 0 ≤ n < 64 | czytanie poprawne; n = kod KW6 znaku kończącego liczbę |
| n < 0 i `\|n\|` ≥ 128 | liczba za duża; `\|n\|−128` = kod ostatnio przeczytanego znaku |
| n < 0 i 64 ≤ `\|n\|` < 128 | liczba za mała; `\|n\|−64` = kod ostatniego znaku |
| n < 0 i `\|n\|` < 64 | inne błędy; `\|n\|` = kod ostatniego znaku |

### 8.4. `DRD`: parametry i przykłady

Argumenty: 1 – blok (liczba), 2 – `I` pozycje przed kropką, 3 – `J` po kropce, 4 – `K` minimalna liczba cyfr znaczących (jak w `DRUKUJ`), 5 – `S` ułamkowe, układ spacji [G 316]. Parametry `K = 0` i `S = 0000.0000.0000.0000` (G zapisuje `S [0000.0000.0000.0000.`) są podstawiane automatycznie na starcie [G 317–318]. Warunek `|K| ≤ |I| + |J| ≤ 40`; drukuje co najwyżej 27 cyfr znaczących, resztę zerami [G 319]. Ujemne `I`: spacja zamiast `+` przed dodatnią; ujemne `J`: brak miejsca na znak, wiodące zera zamiast spacji (znak minus „w środku liczby”); ujemne `K`: spacja zamiast `+` przed dodatnim wykładnikiem [G 317–318].

Tabela G [G 319], blok `A` zawiera 123456789, `AS [5040.0000.0000.0000.0000` (tak w druku: 20 cyfr oktalnych; długa stała ma ≤ 16 cyfr [G 28], więc druk jest niespójny lub odczyt ma nadmiar, odczyt niepewny):

| zdanie | wynik (␣ = spacja) |
|---|---|
| `( ) = DRD (*A,10,1)` | `␣+123456789.0` |
| `( ) = DRD (* A,-10,1)` | `␣␣123456789.0` |
| `( ) = DRD (* A,10,-1)` | `0123456789.0` |
| `( ) = DRD (* A,10,1,2)` | `␣ +123456789.0␣␣␣␣` |
| `( ) = DRD (*A,-10,1,2)` | `␣␣ 123456789.0␣␣␣␣` |
| `( ) = DRD (*A,3,2)` | `+123.46E+6␣` |
| `( ) = DRD (*A,3,2,2,S)` | `+␣12␣3.46␣E+6␣` |
| `( ) = DRD (* A,-3,2,-2,S)` | `␣␣12␣3.46␣E␣6␣` |

(Przykłady z `S` wymagają, by `S` było zadane; spacja przy bicie 1 odpowiada pozycji.) Można podstawić parametry raz: `PODSTAW : DRD (.,-3,2,-2,S)` i wołać `( ) = DRD (* A)` [G 319]. Szczegóły formatowania należą do rozdziału 07.

---

## 9. Różnice ZAM-2 ↔ ZAM-41 w arytmetyce

### 9.1. Dodatek C G (cytaty dotyczące liczb)

Wstęp Dodatku C: język w pierwotnej postaci „był w istotny sposób związany z własnościami konstrukcyjnymi maszyny ZAM-2” [G 325]. Punkty o liczbach [G 326–327]:

- **c)** „Różnice w długości słów obu maszyn spowodowały różnice w interpretacji operacji logicznych w wyrażeniach logicznych.”
- **d)** „Rejestr kluczy w maszynie ZAM-41 posiada 24 pozycje (poprzednio posiadał 36 pozycji).”
- **g)** „Wprowadzenie działań zmiennoprzecinkowych spowodowało, że funkcja `SKL (.)` nie ma sensu i wystąpienie jej w programie jest błędem. Również z powyższych przyczyn zdania `SKALA DZIESIETNA PARAMETROW`, `SKALA BINARNA PARAMETROW`, `USTAW SKALE DZIESIETNIE`, `USTAW SKALE BINARNIE`, `ZWIEKSZ SKALE DZIESIETNIE 0`, `ZWIEKSZ SKALE BINARNIE 0` straciły sens. Jednakże dla ułatwienia prac adaptacyjnych nowy translator je rozpoznaje jako zdanie poprawne i pomija - traktuje jak komentarz.” [G 326–327]
- **j)** „Jednostką pamięci bębnowej maszyny ZAM-2 było jedno słowo długie i niezależnie od typu liczb przesyłanych na bęben, każda informacja zajmowała jedno miejsce. Obecnie jednostką pamięci bębnowej jest jedno słowo krótkie.” Zamiana adresów bębna dla samych ułamkowych: podwoić adres (`CZYTAJ Z BEBNA OD I+I`, `PISZ NA BEBEN OD 2◊I`); dla bloków o różnych typach „sprawa jest nieco bardziej skomplikowana” [G 327].
- **b)** (pośrednio) dane w kodzie Ferranti (ZAM-2) a KW6 (ZAM-41) [G 326].
- **i)** nowe funkcje języka; funkcje definiowane o tych samych nazwach będą błędnie tłumaczone [G 327].

[pewne]. Dodatek C **nie wspomina** o zmianie reprezentacji liczb całkowitych, nadmiaru, `0^0` itd.; te różnice trzeba wyciągnąć z porównania opisów [wniosek].

### 9.2. Zestawienie różnic (z porównania źródeł)

| zagadnienie | ZAM-2 | ZAM-41 | źródło |
|---|---|---|---|
| ułamkowa | stałoprzecinkowa, 36 b, skala w programie | zmiennoprzecinkowa, 48 b | [C1 19–20; G 28–29] |
| precyzja ułamkowych | ≤ 10 cyfr dz., 35 bitów | 38 bitów mantysy (≈ 11–12 cyfr) | [C1 30; KO 62] |
| zapis literału ułamkowego | ≤ 10 cyfr + kropka, **bez** `E` | dowolna długość? (limit nie podany), z `E` | [C1 30; G 24] [wniosek] |
| całkowita | ≤ 99999 (5 cyfr), do 131071, 18 b | ≤ 8 388 607, 24 b | [C1 32, 21; G 22] |
| zaokrąglenie ułamkowa→całkowita | „zaokrąglona do liczby całkowitej” | „najpierw zaokrąglenie do całości, a następnie pominięcie części ułamkowej” | [W2 137; G 62] |
| `0 * 0` | błąd | 1 | [W2 108; G 50] |
| potęga ułamkowa, A ≤ 0 | błąd | „sens tylko dla podstawy większej od zera” | [W2 108; G 49] |
| nadmiar | jeden rejestr wskaźnika dla całkowitych i ułamkowych | wskaźnik stałoprzecinkowy dla całkowitych; osobno nadmiar zmiennoprzecinkowy (`NIWELUJ`, błędy `ZN/ZP/ZZ`) | [W2 135; G 103, 253, 390] |
| `GDY BYŁ NADMIAR` | zeruje wskaźnik | zeruje wskaźnik | [W2 135; G 103] |
| skale (`USTAW SKALE`, `SKALA ... PARAMETROW`, `ZWIEKSZ SKALE`, `SKL`) | podstawa arytmetyki | rozpoznawane i pomijane jak komentarz; `SKL` błędna | [G 326–327] |
| funkcje `MOD`, `DIV`, `ENT`, `ABS`, `SGN`, `SKL` jako argument podprogramu | niedozwolone jako argumenty | opisane w Dodatku B (`SKL` usunięta) | [W2 115] |
| dwuprecyzja | brak w opisie | `CZD`, `DRD`, `DOD`, `ODD`, `MND`, `DZD`, `IKD`, `IDK` | [G 314–322] |
| słowo logiczne | 18/36 b, oktalnie 6/12 cyfr | 24/48 b, oktalnie 8/16 cyfr | [C1 33; G 26–28] |

---

## 10. Mińsk-22 (M22): różnice w liczbach

- Liczby „całkowite i rzeczywiste”: rzeczywista ma **przecinek** pozycyjny (`3,14`, `003,140`, `-0,3`), całkowita go nie ma (`+2 -328 0 002 1970`); znak `+`/`-` opcjonalny; w liczbie nie może być spacji [M22 11].
- „Największa wartość bezwzględna liczby dziesiętnej wynosi: 68700000000” [M22 11] (≈ 2^36 = 68 719 476 736, [wniosek]: maszyna ma ok. 36-bitowe słowo; typ całkowity i rzeczywisty nie mają w tekście osobnych zakresów).
- Liczby oktalne: poprzedzone `#`, z opcjonalnym znakiem przed `#` (`+ # 0074`, `- # 0000325`, `# 127`); największa `#77777777777` (11 cyfr = 33 bity) [M22 11] [jedno źródło].
- Typ zmiennej z **pierwszej litery** nazwy (całkowite G H I J K L M N O P R, rzeczywiste A B C D E S T U V W X Y Z) [M22 46]. Brak deklaracji `CALKOWITE` [wniosek].
- Dane: „Liczby rzeczywiste można podawać bez przecinka pozycyjnego, natomiast liczby całkowite nie można pisać jako rzeczywiste” [M22 13] (sprzeczne z G 129, gdzie całkowita jest dopuszczalna dla ułamkowej; w M22 dotyczy chyba kierunku odwrotnego: rzeczywista bez przecinka jest dozwolona) [wniosek, sformułowanie niejednoznaczne].
- Przypisanie rzeczywistej do całkowitej: zaokrąglenie do najbliższej całkowitej, połówka nieokreślona (`2,5` → 2 albo 3) [M22 18–19, 52] [pewne].
- Porównania rzeczywistych: `0,1 + 0,1 + 0,1 = 0,3` w układzie dwójkowym nie jest ściśle spełnione, więc `GDY` na rzeczywistych „może nie być jednoznacznie określone” [M22 26] [pewne].
- Priorytety: „W obrębie jednego nawiasu najpierw wykonuje się mnożenie liczb, potem dzielenie, a następnie dodawanie i odejmowanie, w kolejności napisania” [M22 17]; potęga jako podprogram funkcyjny `FPOTADOB(A:B)` = `EXP(B.LOG(A))`, wynik określony dla A > 0 [M22 63] (brak operatora potęgi, [wniosek]).
- Format wydruku `DRLICZBE(p:q)` (p+q ≤ 9, rzeczywiste), `DRLICZBE(p)` (całkowite, p ≤ 11) [M22 56]; szczegóły w rozdz. 07.

---

## 11. Przypadki testowe

Wejście → oczekiwany wynik, z odsyłaczem. `␣` oznacza spację.

### 11.1. Literały

| # | wejście | oczekiwane | źródło |
|---|---|---|---|
| T1 | całkowite `0`, `91`, `8 388 607`, `+ 0`, `+ 025`, `00000000025` | poprawne; `+ 025` = 25 | [G 22] |
| T2 | całkowite `-0`, `-91`, `-8 388 607`, `-0015` | poprawne; `-0015` = −15 | [G 23] |
| T3 | `25.`, `.123`, `2,5`, `8 388 608`, `-8 388 608` jako całkowite | błędne | [G 23] |
| T4 | `+0.`, `-0.`, `19876.01`, `.1234`, `-.123 E-2`, `7.0E+0`, `+7.0E3`, `7.0E+003`, `7E+3` | poprawne ułamkowe; `7E+3` = 7000. | [G 25] |
| T5 | `1`, `3,14`, `1.2 E 125`, `.1 E-100`, `.E2`, `+1.E` jako ułamkowe | błędne | [G 25] |
| T6 | ZAM-2: `45.678`, `.007`, `-2345.`, `+2.7182818284`, `123456789.1`; `3.1415926536`, `-34,56` | pierwsze pięć poprawne, dwa ostatnie błędne | [C1 30] |
| T7 | ZAM-2 całkowite `321`, `-7`, `45678`, `+15`, `-7654`; `987654`, `345.` | pięć poprawnych, dwa błędne | [C1 32] |
| T8 | SB: `1962`, `+1962`, `01962` całkowite, `1962.`, `1962.00` ułamkowe; `-.314` = `-0.3140`; `+2.18E 4`, `-2.18E-2`, `+.218E+2`; błędne `98427381`, `42 738`, `- 42381`, `- 3.183`, `4,57` | jak w tabeli SB | [SB 13–14] |
| T9 | M22 `+2 -328 0 002 1970` całkowite; `+2,0 3,14 003,140 -0,3` rzeczywiste; `+␣2`, `10␣000` | `+␣2` = znak i liczba 2; `10␣000` = dwie liczby 10 i 0 | [M22 11] |

### 11.2. Reprezentacja

| # | wejście | oczekiwane | źródło |
|---|---|---|---|
| T10 | ZAM-41 oktalna `37.1.2` | `000 000 000 000 011 111 001 010` (osiem cyfr: `00003712`) | [G 27] |
| T11 | `4.000 000 0` | `100 000 000 000 000 000 000 000` | [G 27] |
| T12 | pary (oktalna = dziesiętna): `0.7` = `+7`; `0` = `+0`; `400.000.00` = `-0` | identyczne słowa | [G 27] |
| T13 | −21 jako całkowita ZAM-41 | bit 0 = 1, bity 19–23 = `10101`, pozostałe 0 | [JL 24] |
| T14 | liczba 33, zapis oktalny | `00000041` | [JL 26] |
| T15 | ułamkowa = długa oktalna: `0.5` = `2000.0000.0000.0000`; `-0.5` = `6000.0000.0000.0000`; `2.` = `2000.0000.0000.0002`; `0.125` = `2000.0000.4000.0002`; `0.1` = `3146.3146.5.46314.03` (= `3146.3146.5463.1403`) | zgodne ze wzorem `m·2^c` (3.1.3) | [G 29] |
| T16 | zero ułamkowe `+0.` | słowo 1 = `0000.0000`, słowo 2: bit 0 = 1, bity 16–23 = `11111111` (oktalnie `4000.0377`, [wniosek]) | [G 29, 31] |
| T17 | ZAM-2: −26.375 w skali binarnej 9 | `1 \| 000011010 \| 01100 ... 0` | [C1 19–20] |
| T18 | ZAM-2: +33.25 w skali dziesiętnej 2 (binarna 7) | `0 \| 0100001 \| 01 000...0` | [C1 20] |
| T19 | ZAM-2: całkowita 39 | pozycje 0–17: `000000000000100111`, pozycje 18–35: zera | [C1 21] |
| T20 | ZAM-2: słowo `001 011 000 010 110 111 011 000 100 010 101 110` | oktalnie `130267304256` = `130.267.304.256` | [C1 26] |

**Przykład −26.375 (C1 19), wyjaśnienie.** Może się wydawać, że w druku część ułamkowa to `01100...`, a „0.375 = .011”. To **nie jest błąd druku ani zapis w kodzie uzupełnieniowym**: `.01100...0` = 0·1/2 + 1·1/4 + 1·1/8 = 0,375, czyli to samo co `.011` dopisane zerami do 26 bitów części ułamkowej (35 − 9 = 26) [wniosek]. Część całkowita `000011010` (9 pozycji, skala 9) = 26. Znak = 1, a moduł zapisany wprost: **znak i moduł**, nie uzupełnienie do dwóch (w uzupełnieniu do dwóch byłoby `1 111100101 1010...`) [pewne dla przykładu; zgodne z XYZ 11: „znak liczby i moduł”].

### 11.3. Typy i konwersje

| # | wejście | oczekiwane | źródło |
|---|---|---|---|
| T21 | `2 ◊ 3` | 6, całkowity | [G 52] |
| T22 | `2 ◊ 3. 0` | 6., ułamkowy | [G 52] |
| T23 | `4/2` | 2.0, ułamkowy | [G 54] |
| T24 | `7 - 3 + 8 - 4` | (7−3)+(8−4) = 8 | [G 57] |
| T25 | `A = 7.6; I = A` (I całkowite) | I = 8 | [G 62] |
| T26 | `I = 7.5` | I = 8 (połówka w górę) | [G 62] |
| T27 | `I = A; A = I + 1` po T25 | A = 9 (ułamkowe) | [G 62] |
| T28 | `I1=10 * 8./10 * 6.` (I1 całkowite) | wyrażenie ułamkowe 10^8./10^6. = 100.; I1 = 100 [wniosek, odczyt spacji jak w druku] | [G 62] |
| T29 | `I = 10 * 8/102` | potęga 10^8 całkowita przekracza zakres; „wynik będzie niepoprawny”, nadmiar (wiersz niejasny w druku: „102”, [wniosek: 10 * 2]) | [G 63] |
| T30 | `3 * 0`, `0 * 0` | 1; `0 * 0` określona (1) w ZAM-41 | [G 50] |
| T31 | `A * (-3)` | błąd (wykładnik całkowity ujemny); `A * (-3.)` poprawne dla A > 0 | [G 50–51] |
| T32 | `(-7.) * I` poprawne; `(-7.2) * B` błędne | – | [G 50–51] |
| T33 | M22 `Y=A/B  I=Y  C=Y-I` | I = Y zaokrąglone do najbliższej; C = część ułamkowa (może być ujemna); połówka nieokreślona | [M22 18–19] |
| T34 | M22 F1, dane `8 7,2 -3,14`, `DRLICZBE(3:2)` | `␣␣␣8,00 ␣␣␣7,20 ␣␣-3,14` | [M22 12] |

### 11.4. Nadmiar

| # | wejście | oczekiwane | źródło |
|---|---|---|---|
| T35 | `CALKOWITE: A,B,C ... GDY BYL NADMIAR: NASTEPNY, INACZEJ NASTEPNY` | zeruje wskaźnik bez zmiany biegu | [G 104] |
| T36 | `A = B + C`, `GDY BYL NADMIAR: NASTEPNY, INACZEJ 1E`, `A = B/2 + C/2` | przy B + C > 8388607 przejście do `1E` (przykład G: dla (B+C)/2 też nastąpiłoby przekroczenie) | [G 104] |
| T37 | `DRUKUJ (5) : 8000 000 + 7000 000` | wskaźnik TAK, drukowany wynik błędny | [G 113] |
| T38 | `NIWELUJ NADMIARY : TAK`, wynik > (1−2^-38)·2^255 | wartość +(1−2^-38)·2^255 (lub ujemna) | [G 253] |
| T39 | `NIWELUJ NADMIARY : TAK`, wynik ≠ 0 i < 2^-256 | zero ułamkowe | [G 253] |
| T40 | brak `NIWELUJ` lub `NIE` | błąd wykonania `ZN` (nadmiar) / `ZP` (niedomiar), koniec programu | [G 390] |
| T41 | `MOD(5,0)`, `DIV(5,0)` | wskaźnik nadmiaru = TAK, wartość 0 | [G 303] |
| T42 | dzielenie ułamkowe przez zero | błąd `ZZ` | [G 390] |
| T43 | ZAM-2: całkowita > 131071 | nadmiar, wskaźnik = 1 | [C1 21, 32] |

### 11.5. Dwuprecyzja i logiczne

| # | wejście | oczekiwane | źródło |
|---|---|---|---|
| T44 | tabela `DRD` (8.4) | jak w tabeli | [G 319] |
| T45 | `A [ 77.77.77.77.1` (A ułamkowa) | `00.00.00.07.77.77.77.71` | [G 150–151] |
| T46 | `A [ 77.77` | `00.00.77.77.00.00.00.00` | [G 150–151] |
| T47 | `I [ 77` (I całkowite) | `00.00.00.77` | [G 150–151] |
| T48 | `I. [ 12345670.2` (I całkowite) | `00.00.00.01` | [G 150–151] |
| T49 | `TABLICA OKTALNA` ułamkowa z `77.00.77` | `00.77.00.77.0000.0000` | [G 76–78] |
| T50 | `CZYTAJ` całkowitej: `5 6 7`, ułamkowej: `20.53 -68.25 -35.503`; ułamkowa z danej `5` | `5.` (przekształcona na ułamkową) | [JL 93; G 129] |

---

## 12. Wskazówki dla implementacji

**Odwzorować bit w bit (ZAM-41)** [pewne, o ile nie oznaczono inaczej]:

1. Całkowita: znak-moduł, 24 bity, zakres ±8 388 607, dwa zera (`00000000`, `40000000`) [G 27; KO 61].
2. Ułamkowa: `m·2^c`, mantysa 38 bitów (23 + 15), `|c| ≤ 255` (8 bitów) z **oddzielnym bitem znaku** na początku słowa 2; znak mantysy w bicie 0 słowa 1; zero = słowo 1 zerowe, słowo 2 `4000.0377` [G 28–29, 31].
3. Zakres: 2^-256 … (1−2^-38)·2^255; nad- i niedomiar wg `NIWELUJ` (nasycenie i zero lub błąd `ZN/ZP`) [G 24, 253].
4. Przypisanie ułamkowa → całkowita: **zaokrąglenie do całości (połówka w górę dla dodatnich), potem odcięcie** i kontrola zakresu 23 bity z ustawieniem wskaźnika [G 62].
5. Typ wyniku `+ - ◊ *`: całkowity tylko przy dwóch całkowitych; `/` zawsze ułamkowy [G 58].
6. `GDY BYL NADMIAR` odczytuje **i zeruje** wskaźnik; wskaźnik nie jest zerowany przez nic innego i jest „lepki” [G 103].
7. Ułamkowa do 10^77: literały z `E` (G 24); przekroczenie zakresu literału to błąd translacji (`1.2 E 125`, `.1 E-100`).
8. Relacje `GDY a > b` i `a = b` z dwoma zerami (znaki ±): `>` niespełnione, `=` spełnione niezależnie od znaków [G 85, 87].
9. `ENT` bez zaokrąglenia; `MOD`/`DIV` z zerem: nadmiar i wynik 0 [G 303–304].
10. Potęga: wykładnik całkowity < 0 błędny; ułamkowy wymaga podstawy > 0; `0 * 0` = 1 (zgodnie z typem podstawy: `1` całkowite lub `1.` ułamkowe) [G 49–50].

**Niedookreślone (decyzja interpretera, [wniosek])**:

- Wartość „błędna” po nadmiarze całkowitym (zawinięcie modulo 2^23? nasycenie? 24-bitowe uzupełnienie?). Rekomendacja: zawinięcie 24-bitowe (znak-moduł 23 bity) z flagą, bo zbliża do sprzętu, ale z możliwością ostrzeżenia, bo programy poprawne nie powinny od tego zależeć.
- Zaokrąglanie mantysy 38 bitów: w stałych dziesiętnych, wynikach `+ - ◊ /`, funkcjach. Rekomendacja: poprawne zaokrąglenie do najbliższej parzystej (IEEE-podobne) lub obcięcie, z jednym przełącznikiem; potwierdzenie wymaga porównania z wydrukami z JL (PDF 107–160) i G (przykłady z wynikami).
- Zaokrąglanie ujemnych połówek przy konwersji ułamkowa → całkowita.
- Dzielenie przez zero a `NIWELUJ TAK`.
- Format `ZERO` ujemne (`-0.`): czy translator zapisuje słowo 1 z bitem znaku 1?
- Dokładna normalizacja i zaokrąglanie funkcji dwuprecyzyjnych.

**ZAM-2** (jeśli interpreter ma obsługiwać):

- Słowo 36-bitowe: `±M`, M 35-bitowe; skala dziesiętna N ↔ binarna k(N) z tabeli (3.2.2); wartość = `±M·2^(k−35)`. Mnożenie i dzielenie wymagają przeskalowania wyniku do bieżącej skali (`USTAW SKALE`); reguły zaokrąglania nie są podane [wniosek].
- Całkowita 18-bitowa w lewej połowie komórki, zakres ±131071; konwersja całkowita → ułamkowa „zgodnie z aktualnie ustaloną skalą” [W2 137].
- `0 * 0` i potęga ułamkowa z podstawą ≤ 0 to błędy wykonania (ZAM-2) [W2 108].
- Jedna flaga nadmiaru dla całkowitych i ułamkowych [C1 31–32].

**Wspólne**: skale `USTAW SKALE ...` w programie ZAM-41 trzeba przyjmować i **ignorować** (komentarz) [G 326–327].

---

## 13. Pytania otwarte

1. **Wartość po nadmiarze całkowitym** (ZAM-41 i ZAM-2): źródła mówią tylko „błędna” [G 58, 62; C1 31–32]. Czy jest to zawinięcie sprzętowe?
2. **Zaokrąglanie/obcinanie** mantysy w stałych `E` i w wynikach działań zmiennoprzecinkowych ZAM-41. KO podaje tylko `am_z := am_z + pao_z(x)` bez trybu zaokrąglenia [KO 76–78]; przykład 0.1 nie rozstrzyga (3.1.4).
3. **Zaokrąglenie ujemnych liczb ułamkowych do całkowitych** (−7.5, −7.6) w ZAM-41: G ilustruje tylko dodatnie [G 62]; M22 deklaruje połówkę jako nieokreśloną [M22 19].
4. **Rys. 4 w G (PDF 31)** rysuje bit znaku mantysy = 1 i podpis „m(−)” dla 0,1, a tabela G 29 podaje `3146.3146...` (znak plus) [sprzeczność]. Podpis „mniej znacząca część m (14531400)” nieodczytany.
5. **Dolna granica zakresu** ułamkowych: G 2^-256 vs KO ≈ 2^-255(1−2^-38) ≈ 2·10^-77 [sprzeczność drobna, G 24 vs KO 63].
6. **JL 73 a G 25**: czy `62`, `551`, `0` bez kropki są dopuszczalne jako ułamkowe w programie (JL) czy tylko jako dane (G 129)? [sprzeczność].
7. **Dzielenie przez zero** w ZAM-41: czy `NIWELUJ NADMIARY : TAK` zmienia zachowanie (kod błędu `ZZ` [G 390] vs wartość max)? W ZAM-2: czy dzielenie przez zero ustawia wskaźnik nadmiaru?
8. **ENT dla liczb ujemnych**: obcięcie ku zeru czy `floor`? [G 304 nie mówi; KO 72 sugeruje obcięcie dla opisu rozkazów].
9. **Zakres literału całkowitego** w ZAM-2: forma „≤ 5 cyfr” [C1 32] a zakres 131071 [C1 21].
10. **SB (≤ 7 cyfr całkowitych)** vs G (≤ 8 388 607) [SB 13 vs G 22].
11. **Ujemne zero ułamkowe** `-0.`: zapis słowa 1 po transpozycji zera [G 29].
12. **Dwuprecyzja**: normalizacja, zaokrąglenie, zachowanie `ABD` [G 314]; wartość `S` w przykładzie DRD ma 20 cyfr oktalnych [G 319].
13. **a_4 w C1 (`15384`)** i **a_10 w W2 (`34359 748368`)**: błędy druku; wartości z 2^k [pewne], ale obrazu stron nie sprawdzano.
14. **Skale ZAM-2**: czy `USTAW SKALE` jest globalnym stanem wykonania i czy zmienne mają własne skale? Notatki C1/W2 (niepełne): `USTAW SKALE` „zmiennych ułamkowych prostych i indeksowanych” [cz1_b.md; wyd2_05_rozkazy.md]; W2 108 mówi o jednej bieżącej skali wyrażenia.
15. **M22**: zakresy całkowitych i rzeczywistych, reguły nadmiaru; źródło podaje tylko 68 700 000 000 dla liczb dziesiętnych [M22 11].
