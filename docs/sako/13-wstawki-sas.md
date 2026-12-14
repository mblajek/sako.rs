# 13. Wstawki w języku SAS

Rozdział opisuje zdania `JEZYK SAS` i `JEZYK SAKO`, czyli fragmenty programu SAKO pisane wprost w języku symbolicznym maszyny (SAS, "System Adresów Symbolicznych"). Najwięcej wiadomo o ZAM-41. Dla ZAM-2 są tylko zdawkowe wzmianki (sekcja 6).

**Źródła główne.** ZAM-41: G (PDF 178–179: zdanie `JEZYK SAS`; Dodatek E, PDF 335–337: nazwy rozkazów; Dodatek F, PDF 338–376: budowa wstawek, podprogramy, biblioteka; Dodatek G i L: błędy), SAS41 (PDF 5–28: pełny język SAS, z którego wstawki są podzbiorem). ZAM-2: W2 (PDF 122–123, 190, 215), C1 (notatki, `_notatki_niepelne/cz1_b.md`), G Dodatek C (PDF 326). Mińsk-22 pominięty.

Odesłania: tabela rozkazów maszyny i znaczenie poszczególnych rozkazów (Dodatek E) → [zam-41/rozkazy.md](../zam-41/rozkazy.md) (nie jest tu przepisywana; w sekcji 2.9 podano tylko schemat kodowania i uwagi o rozkazach programowanych). Model pamięci, rozmiary zmiennych i adresy bloków → [06-deklaracje-i-pamiec.md](06-deklaracje-i-pamiec.md). Podprogramy SAKO, `PODPROGRAM`, argumenty formalne i aktualne → [08-podprogramy-i-rozdzialy.md](08-podprogramy-i-rozdzialy.md) (sekcja 4). Kody znaków KW6 → [02-leksyka-znaki-kody.md](02-leksyka-znaki-kody.md). Czołówka, `BIBLIOTEKA`, komunikaty błędów → [10-system-translator.md](10-system-translator.md). Gramatyka zdań → [11-gramatyka.md](11-gramatyka.md).

---

## 1. Po co wstawki i jak je wpisać

### 1.1. Zdanie `JEZYK SAS` (ZAM-41)

```
JEZYK SAS [:] [b1, b2,...,bn]
```
[G 178]. `b_i` to nazwy zmiennych prostych lub bloków (przed nazwą bloku może stać gwiazdka, jest nieistotna). "Dwukropek jest nieistotny. Listę nazw można przenosić." [G 178] [pewne]

Zdanie dostarcza translatorowi dwóch informacji i "nie tworzy programu wynikowego" [G 178] [pewne]:

1. Dalszy ciąg programu, aż do zdania `JEZYK SAKO`, jest napisany w języku SAS. Odcinek od `JEZYK SAS` do `JEZYK SAKO` włącznie to **wstawka**.
2. Identyfikatory z listy, użyte "we wszystkich dalszych wstawkach", są **zmiennymi SAKO**. Wszystkie pozostałe identyfikatory we wstawkach są **etykietami SAS**. Zalecenie: deklarować wszystkie zmienne przy pierwszym wystąpieniu `JEZYK SAS`.

Skutek [wniosek]: lista działa kumulatywnie na wszystkie późniejsze wstawki programu (rozdziału), a nie tylko na bieżącą. Druga wstawka w przykładzie G (`JEZYK SAS` bez listy) nadal widzi `A` i `I` z pierwszej [G 179]. Źródło nie mówi wprost, czy kolejna lista rozszerza poprzednią, czy ją zastępuje (pytanie 3).

Powrót do SAKO: zdanie `JEZYK SAKO` (należy do wstawki, "włącznie") [G 178]. Użycie `JEZYK SAKO` w programie, który jest w SAKO, to błąd translacji nr 29 [G 379]. Zła lista parametrów `JEZYK SAS` to błąd 57 [G 380].

Zdanie jest wymienione w Dodatku D wśród "zdań opisujących wstawki" razem z `BIBLIOTEKA`; zapis `JEZYK SAS [:] A,*B,...` [G 333] [pewne].

### 1.2. Przykład z G [G 179]

```
CALKOWITE : I,J
BLOK (4) : A,B
   I = 1
   ----------
A (I) = 7.1
JEZYK SAS : A,I
   ----------          (pierwsza wstawka: trzy wiersze kresek = kod SAS)
JEZYK SAKO
A(I + 1) = PWK (9.9)
JEZYK SAS              (następna wstawka, bez listy)
   ----------
JEZYK SAKO
   STOP NASTEPNY
   KONIEC
```

Kreski to w druku skrót "tu jest kod SAS"; treści wstawek nie podano.

### 1.3. Po co (motywacje autorów) [G 338] [pewne]

1. W języku SAS napisano "dużą ilość bibliotecznych funkcji języka", które w ten sposób można wykorzystać (makrorozkazy, sekcja 4).
2. "Pewne fragmenty programu pisze się wygodniej w języku symbolicznym niż w autokodzie."

Dlaczego podzbiór SAS: aby "nie mnożyć niepotrzebnie ilości języków symbolicznych dla tej samej maszyny", a pełna realizacja SAS "była niemożliwa i niewskazana". Wstawką jest podzbiór języka M-SAS (wg przypisu: "ZAM-41 oprogramowanie część II, Język SAS", czyli SAS41). Translator pozwala też na pewne "naturalne rozszerzenia pewnych pojęć" (np. adres stały jako suma, sekcja 2.5), które G opisuje, bo "wydają się być pożyteczne".

Przy opisie wstawek zakłada się znajomość maszyny ZAM-41 [G 338].

### 1.4. Ograniczenia

| Ograniczenie | Źródło |
|---|---|
| Wstawka nie ma bezpośredniego dostępu do funkcji języka SAKO ani do podprogramów napisanych w SAKO; wołać je można "pośrednio" (przez budowę podprogramu, sekcja 5). | [G 349] [pewne] |
| Wstawka jest podzbiorem SAS: nie ma sekcji (`SEST`, `SEWY`, `KONS`, `KONP`), bloków (`POCZ`/`KONI`), prodefinicji (`PROD`), `LOKO`, `WSPO`/`ZEWN` itd. Dozwolone są: rozkaz, makrorozkaz, `REZE`, stała tekstowa, liczba. | [G 339] [pewne]; pełny SAS: [SAS41 15–28] |
| Stałe nie są "automatycznie listowane": `UMB + 7` to błąd, a `UMB '.3B1'` także (tekst w adresie niedozwolony). W SAS41 stała w adresie trafia na listę stałych sekcji. | [G 352]; [SAS41 14] [pewne] |
| Wstawki ZAM-2 nie są akceptowane przez translator ZAM-41 (inny język symboliczny). | [G 326] [pewne] |
| Rozkazy SAKO `ROZDZIAL`, `KONIEC`, `IDZ DO ROZDZIALU` nie mają odpowiedników w SAS (ZAM-2). | [C1 notatki] [jedno źródło] |
| Identyfikator etykiety: znaczące są tylko pierwsze 4 znaki; nazwa funkcji S: pierwsze 3 znaki. | [G 339, 348] [pewne] |

---

## 2. Budowa wstawki (Dodatek F, ZAM-41)

### 2.1. Ogólny układ [G 339]

- Znaki nieistotne (Dodatek A) są pomijane, w szczególności spacja.
- Wstawka to ciąg **instrukcji**, każda może mieć przed sobą ciąg etykiet.
- **Separator instrukcji**: przecinek, znak nowej linii (LF) albo komentarz SAS. Ciąg separatorów równa się jednemu.
- **Separator etykiety**: nawias okrągły zamykający `)`. Między `)` a następną etykietą może stać separator instrukcji.
- Etykieta ma postać identyfikatora SAKO (nazwy zmiennej prostej); znaczą pierwsze **cztery** znaki.
- Instrukcją jest: rozkaz, makrorozkaz, dyrektywa `REZE`, stała tekstowa, liczba dziesiętna, liczba oktalna.

Przykład układu etykiety i instrukcji [G 352]: `ETYK)UMA Z + 2 - 4/20 +`.

[wniosek] W pełnym SAS etykietę kończy `)` lub `:` [SAS41 7, 15]. We wstawce dwukropek na początku wiersza jest komentarzem (sekcja 2.2), więc jako terminator etykiety G wymienia tylko `)`.

### 2.2. Komentarz [G 339–340] [pewne]

- Zwykły: od `/*` do `*/`, dowolny tekst bez `*/`; może zajmować wiele wierszy.
- Dodatkowo komentarz SAKO: wiersz zaczynający się od dwukropka. Może wystąpić tylko w osobnym wierszu i "nie jest separatorem".

```
/* TO JEST JEDEN KOMENTARZ
   WE WSTAWCE SAS
   : : - - - - -
   :  [s]      - 1.7-
*/
```

### 2.3. Liczba dziesiętna [G 340–341]

- **Całkowita**: ciąg cyfr dziesiętnych, opcjonalnie ze znakiem; zakres 0–8388607 (2^23 − 1); zajmuje **jedno** słowo.
- **Ułamkowa**: forma jak liczba ułamkowa SAKO (może mieć `E`), opcjonalnie ze znakiem; zajmuje **dwa** słowa i "jest zawsze sprowadzana przez translator do postaci zmiennoprzecinkowej".

Poprawne: `+7, 2456, 0.4,-13.2 E12, 0,-0432`, `-0` (komentarz: "Bit na najwyższej pozycji słowa"), `1 E - 7, 1.E+3, 1 E3`.
Błędne: `8766543` (poza zakresem całkowitej), `1 E93` (poza zakresem ułamkowej), `E70` (to nie liczba ułamkowa).

[wniosek] `-0` daje słowo z samym bitem znaku (pozycja 0). Format słowa zmiennoprzecinkowego (2 słowa: mantysa i wykładnik) → rozdział o ZAM-41 / [03](03-liczby-i-arytmetyka.md).

### 2.4. Liczba oktalna [G 341]

Dla odróżnienia od dziesiętnej poprzedza ją `=`; nie wolno pisać kropek między cyframi (inaczej niż w SAKO). Znaczenie jak liczb oktalnych krótkich i długich SAKO. Spacje nieistotne.

Poprawne: `=12345670`, `=00776502`, `=12 34 56 70`, `=123456701` (długa), `=000777666.` (też długa; kropka na końcu).

[wniosek] Krótka = 8 cyfr oktalnych = jedno słowo 24-bitowe (8 × 3 bity); długa (9 lub więcej cyfr, albo kropka końcowa) = dwa słowa. Dokładna reguła długości (czy kropka końcowa wymusza długą, ile cyfr dopuszczono) → [03](03-liczby-i-arytmetyka.md); G Dodatek G, błąd 9: liczba oktalna ma "więcej niż 16 cyfr lub cyfrę 8 lub 9" [G 378].

### 2.5. Stała tekstowa [G 342–343]

Mieści w jednym słowie od jednej do czterech liczb będących kodami znaków KW6. Zapis: ciąg **reprezentacji kodów** w apostrofach.

- **Prosta reprezentacja**: litery, cyfry oraz `, + - : / ; = ◊ [ ] > ?` oznaczają swoją wartość w KW6 (Dodatek A).
- **Złożona reprezentacja**: `.A` … `.R` (kropka i litera):

| Repr. | Znak | Kod | Repr. | Znak | Kod |
|---|---|---|---|---|---|
| .A | ' (AP) | 12 | .J | ? (QS) | 18 |
| .B | SP | 1 | .K | ES | 19 |
| .C | LF | 58 | .L | SO | 20 |
| .D | . (FP) | 2 | .M | SI | 47 |
| .E | NU | 0 | .N | FF | 60 |
| .F | [ (LB) | 14 | .O | CS | 61 |
| .G | ] (RB) | 15 | .P | CR | 62 |
| .H | < (LT) | 16 | .Q | DE | 63 |
| .I | > (GT) | 17 | .R | ◊ (N6) | 59 |

[G 342] [pewne]. "Niektóre liczby można kodować na jeden z dwu sposobów" (np. `[` jako `[` i `.F`).

Rozmieszczenie w słowie: pierwszy kod w pozycjach 0–5, drugi w 6–11 itd.; przy mniej niż czterech reprezentacjach reszta słowa to zera [G 343] [pewne].

Przykłady poprawne [G 343]: `'TO.BJ', 'EST.B', 'CIAG', 'STAL', 'YCH.C'` (razem tekst "TO JEST CIAG STALYCH"), `'[7] '` i `'.F7.G'` (dwie stałe o tej samej wartości). Błędne: `'ALAMA'` (5 reprezentacji), `'ALA"` (apostrof nie może być reprezentacją), `'BCK.'` (kropka nie jest reprezentacją).

Błąd translacji 15: tekst "zbyt długi lub zawiera niedozwolone znaki" [G 379].

**Pełny SAS (SAS41)** ma tekst dłuższy (po 4 znaki w słowie, bez limitu 4) z **replikatorem** cyfrowym: `.[cyfra]φ` powtarza symbol (np. `.9B` = 9 spacji, replikator ≠ 0) [SAS41 9–10]. We wstawce G replikatora nie wymienia [wniosek: nie ma go]. W SAS41 spacja, nl i r5 wewnątrz tekstu są pomijane [SAS41 9] (zgodnie z regułą "spacja nieistotna" G). Nazwy kodów 20 i 47 SAS41 opisuje jako "ml/dl" (małe/duże litery), G jako SO/SI; wartości są te same.

### 2.6. Dyrektywa `REZE` [G 344]

```
REZE n
```
Rezerwuje w programie `n` słów w miejscu wystąpienia; zawartość nieokreślona. Etykieta przed `REZE` wskazuje pierwsze zarezerwowane słowo [G 349]. Pełny SAS ma także `REZE n, liczba`: wypełnia `n` słów podaną liczbą [SAS41 19–20] (we wstawce nie jest wspomniane).

`REZE` jest jedyną dyrektywą dopuszczoną we wstawkach.

### 2.7. Adres stały [G 346–347]

Suma algebraiczna liczb całkowitych i/lub **liczb skalowanych** `a/b`. Liczba skalowana `a/b` = `a · 2^(23−b)`, przy `0 ≤ b ≤ 23`. Adres stały nie może być poprzedzony znakiem i jego wartość oraz wartości składników skalowanych muszą mieścić się w słowie.

Poprawne: `4`, `7 - 2`, `12 - 1/21` (= 12 − 4 = 8), `12/21 - 12/22-4` (= 48 − 24 − 4 = 20). Błędne: `+4` (znak), `3/24` (b > 23), `123/4` (przekracza słowo), `1/0`, `1/1+1/1`.

Adres stały służy jako część adresowa rozkazu, składnik adresu zmiennego i parametr makrorozkazu [G 346].

### 2.8. Adres zmienny [G 348–350]

```
{ zmienna | etykieta | .funkcjaS | * } [ {+|-} adres_stały ]
```

Obliczanie: najpierw adres stały (brak = 0), potem wartość pierwszego składnika, potem suma algebraiczna [G 348].

| Składnik | Znaczenie |
|---|---|
| **zmienna** (z listy `JEZYK SAS`) | adres pamięci wartości zmiennej prostej albo elementu zerowego bloku; typ (całkowita/ułamkowa) nie ma znaczenia. Dla zmiennej **formalnej** podprogramu: adres miejsca przydzielonego nazwie formalnej (patrz niżej). |
| **etykieta** | adres miejsca, do którego translator prześle instrukcję stojącą bezpośrednio po etykiecie (np. pierwsze słowo pola z `REZE`). |
| **funkcja S** (`.AL`, `.SS1`) | nazwa funkcji bibliotecznej SAS poprzedzona kropką; znaczą 3 pierwsze znaki. Pierwsze użycie dołącza podprogram do rozdziału; wartością jest adres wejścia do niego. |
| **`*`** | adres instrukcji, w której występuje. |

Pod adresem zmiennej formalnej może znajdować się [G 349]: wartość zmiennej prostej podstawionej przez wartość; adres bloku podstawionego przez nazwę (z dostawionym bitem modyfikacji B-rejestrem); miejsce na wynik (dla zmiennej prostej z listy wyników).

Poprawne: `A`, `A+7+2/20`, `B-3`, `.AL+5`, `ETYKIETA-6`, `* + 4`. Błędne: `A+B` (dwa składniki zmienne), `3+A` (zła kolejność), `A.7` (kropka nie należy do nazwy) [G 350].

Odwołanie do elementu bloku SAKO: adres zmienny `A + stała` albo rozkaz z modyfikacją B-rejestrem (`+`), przy czym przeliczenie indeksów na przesunięcie wstawka musi wykonać sama [wniosek: G nie opisuje przeliczania indeksów; układ elementów w pamięci → [06](06-deklaracje-i-pamiec.md)]. Należy pamiętać, że zmienna ułamkowa zajmuje dwa słowa, a całkowita jedno [wniosek z G 340 dla liczb; dla zmiennych sprawdzić w 06].

### 2.9. Rozkaz [G 351–352]

```
ope [adr] [+] [*]
```

- `ope`: trójznakowy skrót części operacyjnej (Dodatek E), "reprezentujący sobą wartość liczbową operacji".
- `adr`: adres rozkazu (stały, zmienny albo złożony).
- `+`: rozkaz będzie modyfikowany zawartością B-rejestru. `*`: adresowanie pośrednie.
- Słowo powstaje "przez sumowanie logiczne" wartości części operacyjnej, bitów modyfikacji i wartości adresu [G 351] [pewne].

Dla `adr` pominiętego albo będącego pojedynczą gwiazdką [G 351–352]:

| Zapis | Znaczenie |
|---|---|
| `ope` | część adresowa = 0 |
| `ope *` | adres względny równy adresowi tego rozkazu |
| `ope * +` | j.w., modyfikowany B-rejestrem |
| `ope + *` | część adresowa 0, pośredni, modyfikowany B |
| `ope +` | część adresowa 0, modyfikowany B |
| `ope * * +` (druk: `ope * +  *)`) | adres względny, modyfikowany B i pośredni |

Przy podanym adresie kolejność znaków modyfikacji `+`, `*` jest nieistotna [G 352] [pewne]. Zapis w druku ostatniego wiersza jest zniekształcony (nawias zamykający i dwie gwiazdki w sąsiednich wierszach); odczytano zgodnie z sensem [wniosek].

Przykłady poprawne [G 352]: `UEB 71, PMB .PUS`, `ETYK)UMA Z + 2 - 4/20 +`, `PZA A7 + 3`, `DOA * -12` (adres względny), `LAR 4`, `UMM ETYKIETA` (równoważne `UMM ETYK`, bo znaczą 4 znaki), `PMM A1*` (pośrednio), `SSL .SS1` (funkcja biblioteczna SAS).

**Dodatek E** (PDF 335–337) wylicza 93 skróty z wartością `k/8` lub `48/8+n/14` (np. `SKO 0/8`, `UMA 37/8`, `LAR 48/8+21/14`) [G 335–337]. Zapis `k/8` czyta się jako liczbę skalowaną z sekcji 2.7: `k · 2^15`, tj. kod operacji zaczyna się na pozycji 8 (licząc od lewej, 0 = najstarszy bit). Rozkazy "z grupy 48" (przesunięcia, skoki warunkowe od B itd.) mają dodatkowy podkod `n/14` (`n · 2^9`) [wniosek z definicji skalowania]. Znaczenie rozkazów i kody → [zam-41/rozkazy.md](../zam-41/rozkazy.md).

Rozkazy programowane `P06`–`P11`, `P16`–`P31` są w Dodatku E dostępne jako nazwy, ale ich treść nadaje `PROD` z pełnego SAS, której we wstawce nie ma [SAS41 21–23, 27–28]; użycie takiego rozkazu bez prodefinicji we wstawce jest więc [wniosek] bez sensu (pytanie 7). Zob. też `SDY`/`OWW` (rozkazy zewnętrzne): translator w SAS41 przekształca parametry `SDY` na adres rzeczywisty [SAS41 14]; błędy wykonania 525, 527 (zapętlenie adresu w `SDY`, błędne parametry `SDY`) [G 397–398] wskazują, że wstawki używały wywołań systemu przez `SDY`.

Błędy translacji dla wstawek [G 378–379] [pewne]: 12 "nie jest nazwą części operacyjnej rozkazu we wstawce", 13 "niepoprawna część adresowa rozkazu", 14 "wiersz nie został rozpoznany", 15 "tekst zbyt długi lub niedozwolone znaki".

### 2.10. Makrorozkaz [G 353–354]

```
n (a1, a2, ..., an)
```

- `n`: nazwa makrorozkazu, co najwyżej 20 liter i cyfr, pierwszy znak litera.
- `a_i`: **adresy** (w sensie sekcji 2.7–2.8; mogą mieć modyfikację `+`, `*`). Listę można przenosić do następnych wierszy "zgodnie z regułami przenoszenia list w zdaniach SAKO" (końcowy myślnik; w przykładzie `PISZ2 (A,B,-` / `C,D)`).
- Translator zastępuje makrorozkaz **makrorozwinięciem** z biblioteki funkcji SAS, podstawiając adresy aktualne za parametry formalne. Część rozwinięć odwołuje się do funkcji bibliotecznych, które są "automatycznie dołączane na końcu rozdziału".
- Makrorozwinięcia i funkcje biblioteczne są pisane w pełnym M-SAS, z identyfikatorami najwyżej czteroznakowymi.

Poprawne: `CZYTAJ4 (A)`, `PISZ2 (ALFA, PR, POKR, SKAL)`, `DRUKUJ (A,B+,C*)`, `PISZ2 (A,B,-` + `C,D)`. Błędne: `DRUKUJ (+1, +5, 'Z')` (argumenty nie są adresami), `DRUKUJ (A,B * - 4)` (adres względny `*` liczy się względem rozkazu w rozwinięciu, nie makrorozkazu) [G 354].

Uwaga: "makrorozkazy zajmują więcej niż jedno miejsce pamięci", więc `* + n` w pobliżu makrorozkazu zmienia znaczenie [SAS41 14].

Błędy translacji: 16 (niepoprawna makrooperacja), 47 (błędna składnia), 48 (brak makrooperacji w bibliotece M-SAS), 50 (za mało argumentów), 54 (brak żądanej funkcji w bibliotece M-SAS) [G 379–380].

---

## 3. Asembler SAS dla ZAM-41 (SAS41) w zakresie potrzebnym do wstawek

SAS41 to "ZAM-41. Oprogramowanie. System Adresów Symbolicznych" (IMM, 1969/70), tom drugi, "Język SAS" [SAS41 3]. Wstawka (G) jest podzbiorem tego języka ("M-SAS"). Poniżej to, co pomaga zrozumieć wstawki.

### 3.1. Wiersz i jednostki [SAS41 5–15]

- Podstawowe jednostki: **operacje symboliczne** = część operacyjna + wyrażenie adresowe; typy: rozkazy, dyrektywy, rozkazy programowane, makrorozkazy [SAS41 5].
- Część operacyjna to identyfikator (litera i litery/cyfry). Rozkazy maszyny i rozkazy programowane mają trzy znaki [SAS41 8].
- Z lewej strony operacji lub liczby stoi ciąg etykiet; po każdej `:` albo `)` [SAS41 7]. Nazwa operacji musi być oddzielona od adresu co najmniej jedną spacją; operacje i stałe oddziela co najmniej jeden `nl`. Spacja jest nieistotna tam, gdzie jednostki dzieli inny ogranicznik [SAS41 7].
- Komentarz tylko `/* ... */` [SAS41 7, 15]. Znak `-` przed `nl` przenosi listę w `ZEWN`, `WSPO`, `LOKO` [SAS41 7] (we wstawce G przenoszenie listy makrorozkazu w ten sam sposób, sekcja 2.10).
- Zbiór znaków: litery, cyfry, `+ - * / ( ) = . , ' : ;`, spacja, nl, r5 [SAS41 7].

W G separatorem instrukcji jest też przecinek (`UEB 71, PMB .PUS`) i komentarz, a w SAS41 operacje oddziela `nl` [SAS41 7; G 339] [sprzeczność niewielka; wstawka ma więc luźniejszą składnię od SAS].

### 3.2. Etykiety symboliczne [SAS41 9, 15–19]

- Wystąpienie etykiety na lewo od operacji (lub na liście `LOKO`) to jej **deklaracja**; etykieta jest nazwą tego miejsca sekcji.
- Etykiety można używać tylko w sekcji, w której ją zadeklarowano, chyba że jest na liście `ZEWN` (używana) i `WSPO` (deklarowana w drugiej sekcji) [SAS41 9, 20–21]. Wstawka ma jedną, anonimową sekcję: etykiety są lokalne dla niej, a nazwy zmiennych SAKO pochodzą z listy `JEZYK SAS` [G 178] [wniosek].
- Bloki `POCZ`/`KONI` ograniczają zasięg etykiet (we wstawkach ich nie ma) [SAS41 18–19].

### 3.3. Liczby i wyrażenie adresowe [SAS41 11–14]

Pełny SAS ma szersze formy niż wstawka (G):

- `<całkowita>` z pozycją `/m` (mnożona przez `2^(23−m)`), `<całkowita złożona>` (suma całkowitych tego samego znaku, jedno słowo), `<ułamkowa>` `.../m` (dwa słowa, `m` 1–46), `<zmiennoprzecinkowa>` `ułamek E± cyfry` (zapis zmiennoprzecinkowy), `<oktalna>` `=cyfry[/m]` (jedno słowo, `m` 0–23, mnożenie przez `2^(24−m)`) [SAS41 11–12].
- `<adres>` = adres rzeczywisty | symboliczny | zwrotny `*`, a po nim `±parametr`, `+` (modyfikacja B), `*` (pośredni), `=` (argumentem jest wartość adresu, nie zawartość miejsca) [SAS41 12–13]. Przykłady: `X`, `X+2`, `X+`, `Y =`, `A23 + 4 + =*`.
- Równoważność: `OPE* ≡ X : OPE X` [SAS41 13].
- Wartość adresu powyżej `2^15` unieważnia całą operację [SAS41 14]; 15 bitów adresu.
- Stała (liczba lub tekst) użyta jako adres trafia na **listę stałych** sekcji (na końcu sekcji, przed polami `LOKO`), a wartością adresu jest adres stałej [SAS41 14]. We wstawce tej funkcji nie ma (sekcja 1.4).

W G adres ma prostszą, własną gramatykę (suma stałych skalowanych + jeden składnik zmienny, bez `=`), co G nazywa "naturalnym rozszerzeniem pojęć" [G 338] [wniosek: translator wstawek jest uproszczony].

### 3.4. Dyrektywy SAS41, które wstawka pomija [SAS41 15–27]

`SEST`/`SEWY`…`KONS` (sekcja stała/wymienna), `KONP nazwa[,etykieta]` (koniec programu i punkt startu), `POCZ`/`KONI` (blok), `REZE`, `WSPO`/`ZEWN` (etykiety zewnętrzne), `FUNK .nazwa` (dołączenie podprogramu bibliotecznego; nazwa ≤ 3 znaki), `PROD`/`KPRO` (definicja rozkazu programowanego, kody 16–30, nie więcej niż 15), `PODP`/`KOPO` (podprogram SAS), `LOKO`/`PALI`/`COLI` (rezerwacja pól na końcu sekcji ze stosem licznika), `PMPD`/`PMPO`/`PMBD`/`PMBO` (post mortem). Wstawka z tych dyrektyw dopuszcza wyłącznie `REZE`. Dołączanie funkcji bibliotecznych przez nazwę `.xxx` w adresie jest odpowiednikiem `FUNK` [G 349; SAS41 21].

Pełny SAS ma też makrorozkazy `IDŹ DO SEKCJI`, `CZYTAJ1–4`, `PISZ1–4`, `DRUKUJWIERSZ`, `DRUKUJZNAK`, `SZUKAJSLOWO`, `DRUKUJKOLUMNE` [SAS41 28–39]; lista G (sekcja 4) jest inna i dotyczy zagadnień numerycznych. [wniosek] G wymienia `CZYTAJ4` i `PISZ2` w przykładach poprawnych makrorozkazów [G 354], więc rodzina `CZYTAJ`/`PISZ` jest dostępna we wstawkach; makrorozkazów `IDŹ DO SEKCJI` nie (PODP pomija je, a sekcji we wstawce nie ma).

### 3.5. Układ sekcji w pamięci [SAS41 6, 14]

Sekcje stałe są umieszczane od końca PAO; sekcje wymienne w jednym wspólnym polu (bęben). Lista stałych i pola `LOKO` leżą na końcu sekcji. Dla wstawki w SAKO translator wbudowuje kod wstawki w ciąg kodu programu wynikowego rozdziału, a funkcje biblioteczne dołącza "na końcu rozdziału" [G 353] [wniosek: analogicznie do SAS41, ale nie ma opisu układu pamięci wstawki].

---

## 4. Biblioteka programów i podprogramów (makrorozkazy) [G 357–376]

G wymienia formy makrorozkazów wołających podprogramy biblioteki ("ZAM-41. Oprogramowanie. Część III – BIBLIOTEKA"); opisy metod i zmiennych są w tamtej pracy (poza zakresem). Każdy argument to "adres lub adres adresu" (adres pośredni, `A*`); `Q` to adres, pod który podprogram wraca przy błędzie; `INF` to adres, pod który przesyła informację o wykonalności. Skrót: **PAO** = argument w pamięci operacyjnej, **bęben** = adres rzeczywisty (bębna). "Nazwy makrorozkazów są identyczne z nazwami odpowiednich podprogramów bibliotecznych" [G 376]. Znaczenie parametrów jest dosłowne z druku; parametr `K`/`Q` itd. zob. uwagi.

| Makrorozkaz | Parametry | Opis | PDF |
|---|---|---|---|
| `SCT` | `(ARG, WYNIK, K)` | sin/cos/tg/ctg; K = 0 sin, 4 cos, 10 tg, 16 ctg (podaje się adres wartości K) | 357 |
| `ARS` | `(ARG, WYNIK, Q)` | arcsin x | 357 |
| `ART` | `(ARG, WYNIK)` | arctg x | 357 |
| `EXP` | `(ARG, WYNIK, K)` | e^x (K=0) lub 2^x (K=4) | 358 |
| `LNX` | `(ARG, Q, WYNIK)` | ln x | 358 |
| `PKS` | `(ARG, WYNIK, Q, K)` | pierwiastek 2. (K=0) lub 3. (K=4) stopnia | 358 |
| `PWN` | `(ARG, WYNIK, N, Q)` | pierwiastek n-tego stopnia | 358 |
| `GAM` | `(ARG, WYNIK)` | funkcja Gamma | 359 |
| `GAX` | `(ARG, WYNIK Q)` | Γ(x+1) (w druku brak przecinka przed `Q`) | 359 |
| `BES` | `(ARG, WYNIK, N, Q)` | funkcje Bessela, N = 1..4 | 359 |
| `EIX` | `(ARG, WYNIK, Q)` | E(x) = −Ei(−x) (wzór niepewny [?]) | 359 |
| `DLZ` | `(N, A, B, C, INF)` | działania na liczbach zespolonych, N = 1..7; A, B, C mogą mieć modyfikację B | 360 |
| `SIZ` | `(A, K)` | sin z (K=0) lub cos z (K=4), argument zespolony | 360 |
| `ASZ` | `(A, K)` | arcsin z (K=0) lub arccos z (K=4) | 360 |
| `EXZ` | `(A)` | exp z | 361 |
| `LNZ` | `(A, Q)` | ln z (Q przy zerowym argumencie) | 361 |
| `DZW` | `(A, B, C, N, M, INF)` | dzielenie wielomianów | 361 |
| `AAZ` | `(N, A, B, L)` | współczynniki wielomianu z pierwiastków | 362 |
| `NEW` | `(N, EPS, A, B, X, INF)` | pierwiastki wielomianu (metoda Newtona wg skrótu) | 362 |
| `FAL` | `(N, EPS, H, A, X, INF)` | pierwiastki wielomianu (opis jak wyżej) | 362 |
| `BRS` | `(N, A, X, EPS, S, P, INF)` | pierwiastki rzeczywiste i zespolone wielomianu | 363 |
| `BER` | `(N, EPS, A, INF)` | pierwiastek metodą Bernoulliego | 363 |
| `MUL` | `(N, Z, EPS, A, W, INF)` | pierwiastki wielomianu o współczynnikach zespolonych | 363–364 |
| `MXM` | `(N, M, L, AA, AB, AC)` | mnożenie macierzy, wersja PAO | 364 |
| `MBM` | `(N, M, L, AA, AB, AC, LROB)` | mnożenie macierzy, wersja bębnowa | 364–365 |
| `PPM` | `(N, M, L, BA, BW, BB, K, LICZ)` | mnożenie macierzy przez liczbę (K=0), dodawanie (5), odejmowanie (11) | 365 |
| `TNN` | `(N, M, AA, AB, L)` | transponowanie, wersja PAO (adresy AA, AB bębnowe) | 366 |
| `TNM` | `(N, M, A, L)` | transponowanie, wersja bębnowa (wszystkie adresy PAO; nazwy wersji w druku wyglądają na zamienione) | 366 |
| `GVN` | `(N, AA, AT, L, Z)` | transformacja macierzy | 366–367 |
| `GVS` | `(N, AA, AT, L, Z)` | transformacja macierzy symetrycznej | 367 |
| `CGL` | `(N, A, H, PRA, WYNIK)` | całka metodą Gaussa–Legendre'a (`PRA` = podprogram funkcji podcałkowej) | 367 |
| `SMP` | `(A, B, EPS, K, WYNIK, PRA)` | całka metodą Simpsona | 368 |
| `ROM` | `(A, B, EPS, T, N, WYNIK, PRA)` | całka metodą Romberga | 368 |
| `RUK` | `(N, H, X, PRA)` | układ równań różniczkowych, Runge–Kutta–Gill | 369 |
| `RUB` | `(N, H, X, PRA)` | j.w., wersja bębnowa | 369 |
| `ADS` | `(ARG, Q, PRA, N)` | układ równań różniczkowych, metoda Adamsa | 369 |
| `DRN` | `(X, MI, SIG, WYNIK)` | dystrybuanta rozkładu normalnego | 370 |
| `RYS` | `(NR, N, K, M, Y, X, H, Z)` | wykreślanie funkcji jednej zmiennej | 370 |
| `GBW` | `(N, M, AA, L, INF)` | układ liniowy, Gauss bez wyboru elementu | 370–371 |
| `WAN` | `(WYNIK, N, AA, L)` | wyznacznik (Gauss z wyborem) | 371 |
| `POM` | `(N, AA, L, INF)` | odwracanie macierzy | 371 |
| `GJR` | `(N, M, AA, L, INF)` | układ równań liniowych | 372 |
| `GWP` | `(N, M, L, INF)` | układ liniowy, Gauss z wyborem (wszystkie adresy PAO) | 372 |
| `GZW` | `(N, M, AA, L, INF)` | j.w., wersja bębnowa | 372–373 |
| `HRN` | `(N, M, AA, L, INF)` | układ równań liniowych | 373 |
| `GPD` | `(N, D, M, AA, L, INF)` | układ o macierzy prawie przekątniowej | 373–374 |
| `JAC` | `(N, AA, AU, L, Z, EPS)` | wartości i wektory własne | 374 |
| `LRS` | `(N, AA, EPS)` | wartości własne macierzy trójdiagonalnych symetrycznych | 374 |
| `LRN` | `(N, AA, W, L, EPS)` | wartości własne macierzy podtrójkątnych | 374–375 |
| `QRN` | `(N, AA, W, L, EPS)` | rzeczywiste i zespolone wartości własne macierzy podtrójkątnych | 375 |
| `APX` | `(P, N, X)` | aproksymacja funkcji jednej zmiennej | 375 |
| `APP` | `(P, N, X, B, INF)` | aproksymacja funkcji dwóch zmiennych | 375–376 |
| `PZS` | `(N, M, AT, AC, AW, AP, AB)` | prosty problem simpleksu | 376 |

Uwagi do tabeli [pewne, o ile nie zaznaczono]:

- Spis jest wyczerpujący (53 pozycje, w kolejności druku; ostatnia to `PZS`). Skróty `GAM … GZW … PZS` z promptu odpowiadają początkowi, środkowi i końcowi tej listy.
- Znaczenie `EPS` (żądana dokładność), `N`/`M` (wymiary, liczba równań), `L`/`T`/`X` ("linia robocza", blok zmiennych) jest wyłącznie opisowe; dokładne formaty (np. układ macierzy, kolejność elementów) są w "Części III – BIBLIOTEKA", czyli poza korpusem.
- Adresy "dotyczące PAO" i "dotyczące bębna" są wyróżnione w druku dla każdego makrorozkazu (np. `MXM`: adresy `AA, AB, AC` dotyczą PAO). W tabeli pominięto ten szczegół; kto pisze emulator makr numerycznych, musi wrócić do G 364–376.
- Przy `CGL`, `SMP`, `ROM`, `RUK`, `RUB`, `ADS` parametr `PRA` to adres podprogramu liczącego funkcję podcałkową lub prawe strony, czyli wstawka wywołuje swój własny podprogram SAS napisany według schematu z sekcji 5 [wniosek].
- Znaczenie `K` w `SCT`: sin 0, cos 4, tg 10, ctg 16; w `EXP`, `PKS`, `SIZ`, `ASZ`: 0 i 4; w `PPM`: 0, 5, 11. Należy podać "adres lub adres adresu wartości K" (nie samą stałą), więc stałą trzeba umieścić w słowie (liczbą w instrukcji).

[wniosek] Funkcje języka SAKO (`SIN`, `LN`, `EXP`, `ARC`, itd., [Dodatek B]) są, jak wynika z motywacji G 338 punkt 1, zbudowane na tych samych podprogramach bibliotecznych. Tłumaczenie `SIN(x)` na `SCT` nie jest w G opisane.

---

## 5. Podprogramy SAKO a SAS: budowa i podstawianie argumentów [G 354–356]

Wiedza o podstawianiu "jest potrzebna tylko w przypadku pisania podprogramów w języku wstawek SAS" [G 354]. Reguły semantyczne (przez wartość, przez nazwę, wyniki) → [08](08-podprogramy-i-rozdzialy.md) sekcja 4.

### 5.1. Układ tłumaczonego podprogramu

Zdanie `PODPROGRAM: (*A,B) = F (*C,D,E())` jest, "niezależnie od typów argumentów", tłumaczone na ciąg [G 354] [pewne]:

```
F')   +0
      SKO * + 11  ----+
    C)+0, +0          |
    D)+0, +0          |
   E')+0, +0          |
F") A) +0, +0         |
    B) +0, +0  <------+
```

Etykiety `F'`, `F"`, `E'` są "niedostępne w języku zewnętrznym" [G 355]:

- `F'` = adres początku podprogramu `F` (słowo, w które zapisuje się adres powrotu, następnie skok `SKO` omija obszar parametrów);
- `F"` = adres początku listy wyników `F`;
- `E'` = adres informacji o funkcji podstawionej przez nazwę.

Dla **każdego** parametru formalnego rezerwuje się, niezależnie od typu, **dwa słowa**, w kolejności: najpierw lista argumentów, potem wyników [G 355] [pewne]. Zatem `SKO * + 11` (sam `SKO` + 5 parametrów × 2 słowa = 11) przeskakuje obszar parametrów [wniosek z układu].

### 5.2. Po podstawieniu [G 355]

Dla `D1 = 12` całkowitego i wywołania `(*A1,B1) = F (*C1,D1,E1())`:

```
F')SKO    F" *
    SKO   * + 11
  C)SKO   C1+,   +0
  D)+12,  +0           /* DLA D1 CALKOWITEGO LUB
                          D) +12. DLA D1
                          ULAMKOWEGO */
  E')SKO E1'+, SKO E1" +
                       /* PODSTAWIONO ADRES
                          FUNKCJI I ADRES LISTY
                          WYNIKOW */
F" A) SKO A1 +, +0
    B  +0, +0          /* B1 NIE JEST PODSTAWIO-
                          NE */
```

Wnioski [jedno źródło: jedyny przykład; sens odczytany z układu]:

- Blok przekazany przez nazwę (`C`, wynik `A`): pierwsze słowo pary to rozkaz `SKO adres +` (adres początku bloku aktualnego z bitem modyfikacji B), drugie `+0`.
- Zmienna prosta przekazana przez wartość (`D`): wartość wstawiona do pierwszego słowa (jedno słowo dla całkowitej `+12`, dwa dla ułamkowej `+12.` zapisane jako para wartość/wykładnik); drugie słowo nieużywane przy całkowitej.
- Funkcja przekazana przez nazwę (`E`): para `SKO E1'+` (adres funkcji) i `SKO E1"+` (adres listy wyników funkcji).
- Wynik prosty (`B`), niepodstawiony przez nazwę ("B1 nie jest podstawione"): wartość `B` jest przesyłana do `B1` "w momencie powrotu do programu głównego" [G 356].
- Wywołujący wstawia w `F'` skok do `F"`, tj. **powrót ma nastąpić w miejsce `F"`** [G 356].
- Argumenty formalne podstawiane dalej jako aktualne: "metodą bezpośredniego przenoszenia odpowiednich miejsc pamięci z jednego podprogramu do następnego" [G 356].
- **Wartość funkcji** zwraca się w rejestrze A (całkowita) albo w A,M (ułamkowa) przed powrotem [G 356] [pewne].

### 5.3. Przykład: adres podprogramu `SIN` [G 356]

Cel: wypisać adres początku podprogramu realizującego funkcję `SIN`.

```
CALKOWITE : A
BLOK (0) : A
(*A) = F (SIN( ))
LINIA
DRUKUJ (5) : A
LINIA
STOP NASTEPNY
PODPROGRAM: (*A) = F (SI( ))
JEZYK SAS : A
UMA  A - 2
MNL  B
UEB  0
PZA  A*
WRO  A-4
B) = 7777
JEZYK SAKO
KONIEC
```

Objaśnienie [wniosek; druk bez komentarza]. Układ `F'`(1 słowo) `SKO`(1) `SI'`(2) `A)`(2): `A − 4` = `F'`, `A − 2` = pierwsze słowo informacji o funkcji `SI` (`SKO adres_SIN +`). Kolejno: `UMA A−2` ładuje to słowo, `MNL B` maskuje (etykieta `B` to stała `=7777` na końcu wstawki), `UEB 0` zeruje B, `PZA A*` zapisuje A pośrednio w bloku wynikowym (element 0), `WRO A−4` wraca przez `F'`. Wynikiem jest adres wejścia `SIN`, wypisany przez `DRUKUJ (5) : A`.

Obserwacje:

- `(*A) = F (SIN( ))` (SAKO) podaje w wywołaniu `SIN` jako argument-funkcję; w podprogramie parametr formalny nazywa się `SI`. Według G 180 znaczą pierwsze trzy znaki nazw, ale formalna `SI` ma dwa; podstawianie jest pozycyjne, nie po nazwie [G 181] (zob. [08](08-podprogramy-i-rozdzialy.md)).
- Maska `7777` (oktalnie, 12 bitów) przy 15-bitowym adresie wygląda na skrócenie do 12 bitów [wniosek]; możliwa literówka druku (`77777` byłoby 15 bitów) (pytanie 5).
- W tej wstawce `A` występuje zarówno jako zmienna z listy `JEZYK SAS : A` (formalna, adres z sekcji 2.8), jak i w adresach względnych (`A-2`, `A-4`).

---

## 6. ZAM-2: wstawki SAS w SAKO

Dla ZAM-2 (i XYZ) źródła mają tylko wzmianki; opisu składni wstawek, odpowiednika Dodatku F, **brak w dostępnych źródłach**.

| Fakt | Źródło |
|---|---|
| Deklaracje `JEZYK SAS` i `JEZYK SAKO` istnieją: po pierwszej "następujące po niej rozkazy są napisane w języku SAS", powrót wymaga `JEZYK SAKO`. Zdania nie mają listy nazw zmiennych (inaczej niż w ZAM-41). | [W2 122–123] [pewne] |
| SAS dla XYZ: "Podręcznik programowania w języku maszyny. Systemy SAB, SAS i SO", Prace ZAM 1961, Ser. C Nr 1. SAS dla ZAM-2: "Kompendium programowania w języku SAS", Prace ZAM 1962, Ser. C Nr 2 (inna wzmianka: seria C3). | [W2 123, przypis 6; W2 215] [sprzeczność drobna: C2/C3] |
| W gramatyce W2 wyrażenie `<program w SAS, 65>` (def. 6) jest zdefiniowane przez odwołanie do Kompendium i jego opis "wykracza poza ramy podręcznika". W tekście raz występuje numer 66. | [W2 190, 215; notatki] [sprzeczność numeracji 65/66] |
| W programie w SAS nie można użyć odpowiedników deklaracji `ROZDZIAL`, `KONIEC` ani rozkazów `IDZ DO ROZDZIALU`. | [C1 druk 56 (notatki)] [jedno źródło] |
| Język SAS jest wymieniony jako przykład "języka maszyny" (każdy rozkaz wyszczególniony), z którego zalet SAKO ma uwalniać. | [C1 notatki] |
| Kod wstawek ZAM-2 nie nadaje się do ZAM-41: języki symboliczne się różnią. | [G 326, Dodatek C a)] [pewne] |

Różnice dla przenoszenia programów z ZAM-2 na ZAM-41 związane z wstawkami lub ich otoczeniem [G 326–327; Dodatek C]:

- wstawki trzeba przepisać (inny SAS, inny zestaw rozkazów, słowo 36 vs 24 bity [Dodatek C c)]);
- rejestr kluczy ma 24 pozycje zamiast 36 (to ważne dla wstawek czytających klucze rozkazem `CKA`) [G 326 d)];
- dane programu wynikowego: Ferranti (ZAM-2) vs KW6 (ZAM-41); programy analizujące teksty wymagają przeróbki (dotyczy też wstawek operujących na kodach znaków) [G 326 b)];
- jednostka bębna: ZAM-2 słowo długie, ZAM-41 krótkie [G 327 j)];
- nowe funkcje języka (Dodatek B) mogą kolidować z nazwami użytkownika [G 327 i)]; to samo ryzyko dotyczy nazw makrorozkazów i funkcji S we wstawce [wniosek].

Brak w źródłach: lista rozkazów SAS ZAM-2, format wiersza SAS ZAM-2, sposób wskazywania zmiennych SAKO we wstawce ZAM-2 (G 178 mówi o liście nazw dla ZAM-41; W2 listy nie ma). Zob. pytanie 1.

---

## 7. Przypadki testowe

Dane wejściowe są z G; wartości słów obliczono z reguł (KW6: A–Z = 21–46, cyfra 7 = 55; kod 6-bitowy = 2 cyfry oktalne; pozycja 0 = najstarszy bit słowa 24-bitowego). Dla wstawek, które nie wnoszą wyniku wydruku, oczekiwanym "wynikiem" jest zawartość słowa w programie wynikowym.

| # | Wejście (wstawka) | Oczekiwany wynik | Źródło |
|---|---|---|---|
| T1 | `'TO.BJ'` | słowo `=50430136` (T=50, O=43, SP=01, J=36 oktalnie) | [G 343] |
| T2 | `'EST.B'`, `'CIAG'`, `'STAL'`, `'YCH.C'` | `=31475001`, `=27352533`, `=47502540`, `=55273472` (razem tekst "TO JEST CIAG STALYCH", LF na końcu) | [G 343] |
| T3 | `'[7] '` oraz `'.F7.G'` | oba `=16671700` (`[`=16, `7`=67, `]`=17, zero) | [G 343] |
| T4 | `'ALAMA'`, `'ALA"`, `'BCK.'` | błędy 15 (zły tekst) | [G 343, 379] |
| T5 | `12 - 1/21` jako adres stały | 8 | [G 346] |
| T6 | `12/21 - 12/22-4` | 20 | [G 346] |
| T7 | `+4`, `3/24`, `123/4`, `1/0`, `1/1+1/1` jako adres stały | błędy (znak; b > 23; poza słowem) | [G 347] |
| T8 | `8766543`; `1 E93`; `E70` jako liczby | błędy | [G 341] |
| T9 | `=12 34 56 70` | jedno słowo `=12345670` | [G 341] |
| T10 | `=123456701`, `=000777666.` | liczby oktalne długie (2 słowa) | [G 341] |
| T11 | `UMM ETYKIETA` w programie z etykietą `ETYK)` | to samo, co `UMM ETYK` (znaczą 4 znaki) | [G 352] |
| T12 | `A+B`, `3+A`, `A.7` jako adres zmienny | błędy | [G 350] |
| T13 | `UMB + 7`, `UMB '.3B1'` | błąd (stałe nie są listowane; tekst w adresie) | [G 352] |
| T14 | `DRUKUJ (+1, +5, 'Z')`, `DRUKUJ (A,B * - 4)` | błędne makrorozkazy | [G 354] |
| T15 | `PISZ2 (A,B,-` + `C,D)` | jak jednowierszowy `PISZ2 (A,B,C,D)` | [G 354] |
| T16 | wstawka z SIN (sekcja 5.3) | wypisuje (wiersz po `LINIA`) adres wejścia podprogramu `SIN`; wartość zależy od układu pamięci (nie podano wydruku) | [G 356] |
| T17 | `AL.DZET` w pełnym SAS: `'AL.DZET'` | dwa słowa `=25400256`, `=31500000` (A L . Z / E T 0 0) | [SAS41 9] |
| T18 | `'15.D01.D65.2B MASZYNA.2B ZAM-21.C AUTOR. 9BA` `.DKOWALSKI. CPROGRAM. 4B FUNKCJA. 2B. ASINU S.A.2C'` (SAS41) | tekst wypisany: `15.01.65  MASZYNA  ZAM-21` / `AUTOR          A.KOWALSKI` / `PROGRAM   FUNKCJA  'SINUS'` (zapis spacji w druku niepewny) | [SAS41 10] |

Dla T17 i T18 uwaga: SAS41 nie jest tym samym językiem co wstawka (replikator `.nφ` nie jest we wstawce potwierdzony), więc to testy emulatora SAS, a nie translatora wstawek.

---

## 8. Wskazówki dla implementacji

1. **Interpreter SAKO nie wykona wstawki bez emulatora ZAM-41.** Wstawka jest kodem maszynowym (słowa 24-bitowe) wstawionym do programu wynikowego i współdzielącym pamięć ze zmiennymi SAKO, rejestry A, M, B itd. Opcje [wniosek]:
   - (a) **Błąd** przy napotkaniu `JEZYK SAS`, z numerem komunikatu zbliżonym do G (np. "wstawki SAS nie są obsługiwane"). Wystarczające dla programów zwykłych: wstawki w korpusie G są głównie wywołaniami biblioteki.
   - (b) **Emulacja wybranych makrorozkazów** (tabela w sekcji 4) jako wbudowanych wywołań: `SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN`, `MXM`, `GJR`/`GBW`/`GZW`, `POM`, `WAN`, `SMP`, `ROM`, `RUK`, `DRN` itd. mają jednoznaczny sens numeryczny, ale ich opis w G jest tylko listą parametrów; format macierzy, linii roboczych, kody błędów `Q`/`INF` są poza korpusem. Rozsądne jest ograniczenie się do funkcji elementarnych (`SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN`).
   - (c) **Pełny emulator ZAM-41** (maszyna opisana w docs/zam-41/) wykonujący skompilowane wstawki bit w bit. Wymaga translatora SAS (sekcje 2–3), mapowania zmiennych SAKO na adresy i dołączenia podprogramów bibliotecznych, których kod nie jest w korpusie (tylko ich opisy). Praktycznie wykonalne tylko dla własnych wstawek użytkownika (np. test SIN 5.3), nie dla funkcji bibliotecznych.
   - **Decyzja implementacyjna:** interpreter `sako.rs` realizuje wariant (c) dla wstawek własnych użytkownika (etap 1: kod, stałe, `REZE`, etykiety, adresowanie B i pośrednie, etap 2: ramka podprogramu z §5, nazwy formalne, `WRO F'` z wartością funkcji w A albo A,M, adresy zastępcze funkcji formalnych; makrorozkazy elementarne wg poniższej realizacji; bez pozostałych makrorozkazów i funkcji S); układ pamięci, polityki PO 10.2, 10.5–10.7 i mapowanie zatrzymań na błędy opisuje [interpreter.md §3.7](../interpreter.md).
   - **Realizacja makrorozkazów elementarnych [wniosek, PO 10.9]** (wariant (b) z listy powyżej, tylko `SCT`, `ARS`, `ART`, `EXP`, `LNX`, `PKS`, `PWN`): asembler zastępuje makro znacznikiem (`OWW` z numerem makra) i jednym słowem na parametr (kod 0, bity B/P, adres), a gospodarz po zatrzymaniu emulatora na znaczniku liczy funkcję tymi samymi podprogramami co `SIN`, `LN` itd. w SAKO (G 338: jedna biblioteka). Argumenty to adresy z modyfikacją `+` i `*` liczone w czasie wykonania jak adres efektywny rozkazu; `ARG`, `WYNIK` ułamkowe (2 słowa), `K` i `N` to adresy słów z liczbą całkowitą. Błąd dziedziny z `Q` = skok pod `Q` bez zmiany `WYNIK`; bez `Q` jak błąd funkcji SAKO. Rozwinięcie ma `1 + n` słów, więc `* + n` w pobliżu makra nie zgadza się z oryginalnym makrorozwinięciem (długość nieznana, §2.10, [SAS41 14]). Nieznane `K` to błąd wykonania; liczba argumentów: za mało 50, za dużo 47. Pozostałe makra (w tym `CZYTAJ`/`PISZ`/`DRUKUJ`) dają błąd translacji 48. Brakujące funkcje: `ctg` = `COS/SIN`, `2^x` = `exp(x·ln 2)`, pierwiastek n-tego stopnia przez `exp(ln|x|/n)` (n = 2, 3 jak `PWK`, `PWS`). Szczegóły: [interpreter.md §3.7](../interpreter.md).
   - **Realizacja ramki [wniosek]:** `F'` zawiera ULR z adresem powrotu (interpreter: stała `SAS_RETURN` poza SO; powrót tylko pod adres z `F'` z chwili wejścia do wstawki), a baza+1 ma `SKO` za obszar parametrów; adres funkcji `E'`, `E"` to adresy zastępcze, których wykonanie jest błędem (§8 pkt 6); G nie podaje wydruku przykładu `SIN` (5.3), test oczekuje adresu zastępczego & 7777; interpreter przy trybie ścisłym wymaga w podprogramie `CALKOWITE : A` dla całkowitego bloku wyniku. Szczegóły: [interpreter.md §3.7](../interpreter.md).
2. **Co musi być bit w bit**, jeśli wstawki są wspierane: kodowanie stałych tekstowych (sekcja 2.5, test T1–T3), adres stały skalowany (`a · 2^(23−b)`), zakres całkowitych (0–8388607), liczba ułamkowa jako dwa słowa zmiennoprzecinkowe, znaczenie `+`/`*` w rozkazach i skrócone postaci `ope *` (tabela 2.9), układ podprogramu SAKO (sekcja 5: dwa słowa na parametr, `F'`, `SKO * + 11`, `F"`).
3. **Co można zignorować**: separatory i komentarze (ale wiersz zaczynający się od `:` to komentarz, a w ZAM-41 ma też ten sam sens w SAKO), `REZE` (zarezerwować pole), zasięg etykiet (jedna sekcja).
4. **Parser wstawek bez emulacji**: nawet jeśli wstawki nie są wykonywane, parser SAKO musi poprawnie **ominąć** wstawkę: od zdania `JEZYK SAS` do `JEZYK SAKO` linie nie są zdaniami SAKO (pierwsza kolumna, `:` itp. nie mają znaczenia SAKO). Zdanie `JEZYK SAKO` jest wtedy końcem pomijania. Lista nazw `JEZYK SAS` ma składnię listy SAKO (przenoszenie przez myślnik).
5. **Zmienne całkowite i ułamkowe we wstawce są nietypowane** ("typ zmiennej nie jest uwzględniony" [G 349]): wstawka widzi adres. Emulacja musi więc znać układ pamięci SAKO (06): jedno słowo vs dwa.
6. **Funkcje i podprogramy SAKO wołane z SAS**: tylko przez wzorzec z sekcji 5 (parametr formalny funkcji `E()` i skok `SKO E'`). Bezpośrednie wołanie funkcji SAKO z SAS jest zabronione [G 349].
7. **Błędy**: numery translacji 12–16, 29, 47–50, 54, 57 i wykonania 501–532 (wstawki z wywołaniami `SDY`, taśmy) w [G 378–380, 396–398]. Jeśli interpreter nie obsługuje wstawek, użyć numeru 14 ("wiersz nie rozpoznany przez translator") albo własnego komunikatu [wniosek].

---

## 9. Pytania otwarte

1. **ZAM-2**: brak opisu składni wstawek (W2 i C1 zawierają tylko deklaracje `JEZYK SAS`/`JEZYK SAKO` i odsyłacz do "Kompendium programowania w języku SAS"). Czy `JEZYK SAS` w ZAM-2 miało listę zmiennych? W2 122–123 jej nie podaje [pewne]; G 178 tak dla ZAM-41.
2. **Numeracja** programu w SAS w gramatyce W2: def. 6 podaje `<program w SAS, 65>`, tekst `<program w SAS, 66>` [W2 190, 215] [sprzeczność]. Seria Kompendium: "C, Nr 2" [W2 123] i "seria C3" [W2 215].
3. Czy lista `JEZYK SAS` kolejnej wstawki **rozszerza** czy **zastępuje** poprzednią? [G 178] mówi, że identyfikatory z listy obowiązują "we wszystkich dalszych wstawkach" i w przykładzie druga wstawka bez listy dalej używa zmiennych z pierwszej [wniosek: rozszerza/kumuluje].
4. Dokładne kodowanie rozkazu w słowie (pozycje bitów modyfikacji B, pośredniego i operacji; skład `k/8`, `48/8+n/14`) nie jest w G w pełni opisane; patrz [zam-41/rozkazy.md](../zam-41/rozkazy.md) i opis maszyny ("MASZYNA UŻYTKOWA", poza korpusem).
5. Wstawka `SIN`: maska `=7777` (12 bitów) przy 15-bitowym adresie; czy to literówka (`77777`)? [G 356] Rozstrzygnąć może obraz strony G 356.
6. Znaczenie funkcji SAKO w układzie G 356: formalny parametr funkcji nazwany `SI`, aktualny `SIN` (patrz uwaga 5.3); czy nazwa formalnej funkcji ma znaczenie przy podstawianiu (G 180: "własność identyfikującą mają pierwsze trzy znaki")?
7. Czy rozkazy programowane `P06`–`P31` można we wstawce użyć (definicję daje `PROD`, niedozwolone we wstawce)? Być może przez prodefinicje biblioteczne dołączane makrorozkazami [wniosek; brak potwierdzenia].
8. Pełna lista argumentów i formaty danych makrorozkazów numerycznych jest w "ZAM-41. Oprogramowanie. Część III – BIBLIOTEKA" [G 357], która nie jest w korpusie.
9. `.A`–`.R` w SAS41 opisuje kody 20 i 47 jako "ml"/"dl" (małe/duże litery), w G jako SO/SI; wartości te same [SAS41 10; G 342] [różna nazwa, ta sama wartość].
10. Zapis rozkazu `ope * * +`: druk G 351 jest uszkodzony ("ope * + *)" / "ope * * +)"); odczytano jako adres względny + modyfikacja B + pośredni.
11. Układ pamięci wstawki (czy kod wstawki leży w linii z kodem SAKO, jak łączy się z kodem sąsiednich zdań, czy wymaga jawnego skoku przy wyjściu) nie jest opisany; "wstawka" jako odcinek programu sugeruje wykonanie w kolejności [wniosek].
12. Obraz strony G 354/355 (przykład `F')SKO F" *`) wymaga weryfikacji kolumn, bo odstępy odczytane ze skanu są przybliżone [G 355].
