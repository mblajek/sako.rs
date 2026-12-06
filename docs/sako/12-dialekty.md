# 12. Dialekty: SAKO dla XYZ/ZAM-2 a SAKO dla ZAM-41

Rozdział zbiorczy. Różnice między dialektami są opisane szczegółowo w rozdz. [02](02-leksyka-znaki-kody.md)–[09](09-beben-tasmy.md) i [11](11-gramatyka.md); tu zebrano je w jednym miejscu, uporządkowano i uzupełniono o pełny tekst Dodatku C z G. Mińsk-22 pominięto.

Główne źródła: **G** PDF 325–327 (Dodatek C), **W2**, **C1** (ZAM-2), **G**, **JL**, **SB**, **KO** (ZAM-41). Oznaczenia pewności i dialektów jak w [README](README.md). Tabele poniżej nie powtarzają źródeł w całości; odsyłacze do źródeł są w rozdziałach wskazanych w ostatniej kolumnie.

---

## 1. Kontekst: wersje języka i maszyny

| Wersja | Źródło | Czas | Maszyna | Dialekt |
|---|---|---|---|---|
| Pierwotna | C1 (Prace ZAM, cz. I) | 1961 | XYZ, ZAM-2 | ZAM-2 |
| Wydanie II poszerzone | W2 | 1962, wyd. II ok. 1966 | ZAM-2 (z gramatyką formalną) | ZAM-2 |
| Wersja dla SO141 | G (IMM), SB, JL, KO | 1971–73 | ZAM-41 | ZAM-41 |

Daty wg [zrodla.md](zrodla.md): C1 1961, SB 1971, JL 1972, G ok. 1971–72, KO 1973; dokładny rok W2 nie jest w źródłach przepisanych tu potwierdzony `[wniosek]`. Historia powstania i rodowód wersji: rozdział [historia.md](historia.md).

Dwa fakty istotne dla całego rozdziału:

- ZAM-2 miał słowo 36-bitowe i **stały przecinek ze skalą**; ZAM-41 ma słowo 24-bitowe (krótkie, całkowite) i 48-bitowe (długie, ułamkowe **zmiennoprzecinkowe**) [C1 19–21; G 22–29] `[pewne]` → [03](03-liczby-i-arytmetyka.md) §1.
- Autorzy ZAM-41 uznali, że dalsze wierne odtwarzanie własności ZAM-2 „byłoby z praktycznego punktu widzenia nie wskazane” (Dodatek C, §2). Nie jest to więc „ten sam język na innej maszynie”, lecz dwa pokrewne dialekty.

---

## 2. Dodatek C z G (PDF 325–327) w całości

[G 325–327, druk 317–319] `[pewne]`. Komentarz po każdym punkcie wskazuje, gdzie temat jest opisany szczegółowo.

### 2.1. Wstęp (G 325)

> **DODATEK C — Porównanie języków SAKO dla maszyn ZAM-2 i ZAM-41**
>
> Dwa zasadnicze czynniki wpłynęły na powstanie różnic między językami dla maszyn ZAM-2 i ZAM-41.
>
> 1. Język SAKO, w pierwotnej jego postaci, był w istotny sposób związany z własnościami konstrukcyjnymi maszyny ZAM-2 i wierne odtworzenie własności tego języka na maszynie ZAM-41 byłoby z praktycznego punktu widzenia nie wskazane.
>
> 2. System operacyjny maszyny ZAM-41 (SO141) dostarcza wiele udogodnień programowych (symboliczne wejścia-wyjścia, biblioteka systemu, translatory binarne, możliwość korzystania z taśm magnetycznych). Zachowując ubogi system operacyjny maszyny ZAM-2 pozbawilibyśmy programistę bogatego oprogramowania nowej maszyny.
>
> Podłączenie translatora języka SAKO do systemu operacyjnego SO141 oraz przystosowanie programu wynikowego do korzystania z udogodnień systemu, pociągnęły za sobą konieczność zmiany znaczenia niektórych zdań języka.
>
> Ponadto dla zwiększenia efektywności języka rozszerzono znacznie zakres własności poszczególnych zdań w stosunku do ich pierwotnego znaczenia oraz wprowadzono szereg nowych zdań. W szczególności wprowadzono dodatkowe zdania dotyczące współpracy z taśmami magnetycznymi. Zbiór funkcji języka został również rozszerzony o nowe funkcje.
>
> Dalszy ciąg niniejszego dodatku omawia dokładniej tylko te różnice występujące między omawianymi językami, na które należy zwrócić szczególną uwagę przy adaptowaniu programów napisanych dla maszyny ZAM-2 w celu wykorzystania ich w systemie SO141 maszyny ZAM-41.

Komentarz: „nowe zdania” = zdania taśmowe, `STRONA`, `BIBLIOTEKA`, `PRZESTAW`, `JEZYK SAKO`, translacja warunkowa ([11](11-gramatyka.md) §3.6; taśmy: [09](09-beben-tasmy.md) §2). Wstęp zaznacza, że lista (a)–(j) jest **niepełna**: obejmuje tylko to, na co trzeba uważać przy adaptacji programów. Reszta różnic (liczby, priorytety, `0*0`, format wydruku) wynika z porównania opisów ([§3](#3-tabela-zbiorcza-różnic-zam-2--zam-41)).

### 2.2. Punkty a)–j) (G 326–327)

> Istotne różnice są następujące:

**a)**
> Języki symboliczne używane we wstawkach SAS są różne i wstawki napisane w języku SAS maszyny ZAM-2 nie są akceptowane przez translator języka SAKO maszyny ZAM-41.

Komentarz: wstawki SAS to osobny rozdział [13-wstawki-sas.md](13-wstawki-sas.md); `JEZYK SAS` … `JEZYK SAKO` jako wiersze surowe: [02](02-leksyka-znaki-kody.md) §10 pkt 5. Interpreter SAKO ZAM-2 ze wstawką SAS nie przejdzie bez emulacji maszyny.

**b)**
> Dane programu wynikowego maszyny ZAM-2 były pobierane w kodzie FERRANTI zaś w systemie SO141 w kodzie KW6. Ponieważ wartości tych kodów są różne (patrz DODATEK A) to programy analizujące teksty będą musiały ulec przeróbce.

Komentarz: kody i tabele KW6/Ferranti: [02](02-leksyka-znaki-kody.md) §1.1, §7 (A=21, 0=48, SP=1, NL=58 w KW6). Dotyczy programów używających `CZYTAJ WIERSZ`/`DRUKUJ WIERSZ`: [07](07-wejscie-wyjscie.md) §6.

**c)**
> Różnice w długości słów obu maszyn spowodowały różnice w interpretacji operacji logicznych w wyrażeniach logicznych.

Komentarz: słowo 18/36 bitów (oktalnie 6/12 cyfr) vs 24/48 (8/16 cyfr); przesunięcia `◊` jako rotacje modulo długość słowa: [04](04-wyrazenia.md) §5.4, §9.3; [03](03-liczby-i-arytmetyka.md) §4, §9.2.

**d)**
> Rejestr kluczy w maszynie ZAM-41 posiada 24 pozycje (poprzednio posiadał 36 pozycji).

Komentarz: `GDY KLUCZ` i `KLUCZE`: [05](05-zdania.md) §11 (wiersz `GDY KLUCZ`) i sekcja o `GDY KLUCZ`; pytanie P8 tamże (który koniec rejestru to klucz 0).

**e)**
> Program napisany dla maszyny ZAM-41 musi być poprzedzony ciągiem zdań sterujących (patrz opisy czołówek systemu i translatora) i nie mogą występować żadne informacje między rozdziałami.

Komentarz: czołówki: [10-system-translator.md](10-system-translator.md); rozdziały: [05](05-zdania.md) §10, [08](08-podprogramy-i-rozdzialy.md) §6. JL 86 doprecyzowuje: między rozdziałami dozwolony jest tylko komentarz `[jedno źródło]`.

**f)**
> Końcem wiersza w starej wersji języka jest znak CR (karetka) zaś obecnie jest znak LF (tj. przejście do nowej linii). Różnica ta jest istotna tylko przy liczeniu wierszy będących parametrami tekstowymi zdań TEKST i TEKST WIERSZY.

Komentarz: [02](02-leksyka-znaki-kody.md) §8; `TEKST`/`TEKST WIERSZY`: [07](07-wejscie-wyjscie.md) §4.

**g)**
> Wprowadzenie działań zmiennoprzecinkowych spowodowało, że funkcja SKL (.) nie ma sensu i wystąpienie jej w programie jest błędem. Również z powyższych przyczyn zdania:
>
> ```
> SKALA DZIESIETNA PARAMETROW
> SKALA BINARNA PARAMETROW
> USTAW SKALE DZIESIETNIE
> USTAW SKALE BINARNIE
> ZWIEKSZ SKALE DZIESIETNIE 0
> ZWIEKSZ SKALE BINARNIE 0
> ```
>
> straciły sens. Jednakże dla ułatwienia prac adaptacyjnych nowy translator je rozpoznaje jako zdanie poprawne i pomija - traktuje jak komentarz.

Komentarz: skale: [03](03-liczby-i-arytmetyka.md) §3.2, §9; deklaracje: [06](06-deklaracje-i-pamiec.md) §7–8.

**h)**
> Zdanie KONIEC ROZDZIALU jest w nowym systemie zbędne i jest przez translator pomijane.

Komentarz: [05](05-zdania.md) §10 i §11; [08](08-podprogramy-i-rozdzialy.md) §8.1.

**i)**
> Zbiór funkcji języka został powiększony o nowe funkcje (patrz DODATEK B). Stąd podprogramy lub funkcje definiowane o takich samych nazwach jak nazwy funkcji języka, będą błędnie tłumaczone.

Komentarz: lista funkcji w dialektach: [04](04-wyrazenia.md) §4.1–4.3. Nazwy funkcji i podprogramów mają 3 znaczące znaki [G 32] (→ [06](06-deklaracje-i-pamiec.md) §1), więc kolizja jest łatwa.

**j)**
> Jednostką pamięci bębnowej maszyny ZAM-2 było jedno słowo długie i niezależnie od typu liczb przesyłanych na bęben, każda informacja zajmowała jedno miejsce.
>
> Obecnie jednostką pamięci bębnowej jest jedno słowo krótkie. Stąd dotychczasowa metoda liczenia adresów bębnowych jest poprawna tylko w przypadku przesyłania na bęben zmiennych prostych lub bloków typu całkowitego. Łatwo też jest zamienić stary adres bębnowy na nowy, gdy na bęben są posyłane informacje tylko typu ułamkowego.
>
> Wystarczy wtedy podwoić adres bębnowy (I) występujący w zdaniach:
>
> ```
> CZYTAJ Z BEBNA OD I :
> PISZ NA BEBEN OD I :
> ```
>
> tzn. napisać
>
> ```
> CZYTAJ Z BEBNA OD I+I:
> ```
>
> lub
>
> ```
> PISZ NA BEBEN OD 2◊I:
> ```
>
> Sprawa jest nieco bardziej skomplikowana w przypadku przesyłania bloków o różnych typach.

Komentarz: [09](09-beben-tasmy.md) §1.6 (tabela jednostek, pytanie 7 o mieszane typy).

### 2.3. Zamknięcie (G 327)

> Mimo tak licznych różnic między interpretacją zdań przez translatory pracujące na obu maszynach, większość programów napisanych w języku SAKO dla maszyny ZAM-2 daje się przystosować do pracy na maszynie ZAM-41, bez potrzeby analizy treści programu, postępując według formalnych reguł.

Zob. §4 poniżej.

---

## 3. Tabela zbiorcza różnic ZAM-2 ↔ ZAM-41

Kolumna „Rozdz.” wskazuje sekcję z pełnym opisem i odsyłaczami do źródeł. Pewność: jak w tych rozdziałach; **[DC]** = wprost w Dodatku C.

| Temat | ZAM-2 | ZAM-41 | Źródła | Rozdz. |
|---|---|---|---|---|
| Słowo | 36 b (dł.), 18 b (krótkie, całkowite) | 48 b (dł.), 24 b (krótkie) | C1 19–21; G 22–29 | 03 §1 |
| Typ ułamkowy | stały przecinek, skala w programie; ≤ 10 cyfr dz., 35 b, bez `E` | zmiennoprzecinkowy, mantysa 38 b, z `E`; zakres ok. 10^±77 | C1 19–20, 30; G 24, 28–29; KO 62 | 03 §9.2 |
| Typ całkowity | ≤ 5 cyfr (99999), zakres do 131071 `[sprzeczność]` | ≤ 8 388 607 | C1 21, 32; G 22 | 03 §9.2, 13 p. 9 |
| Skale | `SKALA … PARAMETROW`, `USTAW SKALE`, `ZWIEKSZ SKALE`, `SKL` — podstawa arytmetyki | zdania pomijane jak komentarz, `SKL` błąd **[DC g]** | W2 121–122; G 326–327 | 03 §3.2; 06 §8 |
| Priorytet `+`/`-` | jeden poziom (gramatyka W2 def. 27; lista mocy C1/W2: `-` 4, `+` 5 `[sprzeczność]` wewnątrz ZAM-2) | `-` wiąże mocniej niż `+`: `a+b-c` = `a+(b-c)` | W2 107, 194; C1 41–42; G 54–58 | 04 §2.2, §2.4b; 11 §3.6 |
| Minus jednoargumentowy | wiąże pierwszy iloraz: `-2-4` = −6 | obejmuje całe wyrażenie: `-2-4` = `-(2-4)` | W2 194; G 56–57 | 04 §2.4a |
| Mnożenie / potęga | `×` (też `x`), `*` | `◊` (też `x`, `×` w drukach), `*` | C1 27–28; G 293; JL 82 | 02 §1.4; 04 §1.2 |
| `0 * 0` | błąd | 1 | W2 108; G 50 | 03 §9.2 |
| Potęga, podstawa ≤ 0 | błąd | sens tylko dla podstawy > 0 | W2 108; G 49 | 03 §9.2; 04 §4.6 |
| Zaokrąglenie ułamkowa → całkowita | „zaokrąglona do liczby całkowitej” | zaokrąglenie do całości, potem pominięcie ułamka (7.6 → 8; 7.5 → 8) | W2 137; G 62 | 03 §9.2; 05 T1 |
| Nadmiar | jeden wskaźnik (całkowite i ułamkowe, związany ze skalą) | wskaźnik stałoprzecinkowy dla całkowitych; osobno nadmiar zmiennoprzecinkowy (`NIWELUJ`, błędy `ZN/ZP/ZZ`) | W2 135; G 103, 253, 390 | 03 §9.2; 05 §11 |
| Relacje w `GDY` | `>`, `=`; porównanie przez odejmowanie (`A-B` w skali) | `>` ≡ `]`, `=`; zero=zero: `>` fałsz, `=` prawda; typy mieszane → ułamkowy | W2 134–135; G 85–88; SB 44 | 04 §6; 05 §11 |
| Wyrażenia logiczne | bulowskie, słowa 18/36 b, negacja tylko `(-p)` wg gramatyki | 24/48 b, negacja obejmuje iloczyn; wynik mieszany zawsze długi; przypisanie `[` lub `≡` **[DC c]** | C1 44; W2 195; G 140–151 | 04 §5.4 |
| `DRUKUJ` | `(I)`, `(I.J)`; zbyt małe pole = zatrzymanie z błędem; bez postaci wykładniczej, bez `STRONA`; format zależy od skali | 1–3 parametry, `+0.00`, postać `E±dd`, `STRONA`; zbyt małe pole = minimalny wydruk / wykładnicza | W2 147–152; G 109–116 | 07 §6 |
| Znaki i kody | alfabet dalekopisowy, kod Ferranti 5-bitowy | KW6 6-bitowy (64 znaki), klasy I/N/ND **[DC b]** | C1 12–15, 27–28; G 15, 293–296 | 02 §1, §7–8 |
| Koniec wiersza | CR | LF **[DC f]** | W2 145; G 326 | 02 §8; 07 §6 |
| Długość wiersza | wydruk 69 znaków; brak limitu wiersza źródła w opisie | do 120 znaków istotnych (SB: 128 `[sprzeczność]`) | W2 147, 152; G 17, 378; SB 96 | 02 §8, §11 p. 1 |
| Komentarze | `K)` (cały wiersz) | `K)` lub `:` | W2 155; G 177 | 02 §8, §9 |
| Etykiety | „numer” (cyfra + litery/cyfry/spacje, 4 znaki) | cyfra + litery/cyfry, 4 znaki, `NASTEPNY` | C1 38; G 42–43 | 02 §8; 05 §11 |
| Przeniesienie listy | `-` po przecinku | `,-` i NL (ten sam zapis) | C1 46; G 19 | 02 §8 |
| Deklaracje | `BLOK` zakresy ≤ 5 cyfr; element całkowity 18 b, ułamkowy 1 komórka | zakresy: stałe wyrażenia; całkowity 1 słowo (24 b), ułamkowy 2 słowa; `STRUKTURA` z wyrażeniami | W2 116–122; G 62–80 | 06 §8.2 |
| `TABLICA OKTALNA` | 6 lub 12 cyfr, jednorodna | ≤ 8 (krótkie) lub 9–16 (długie), mieszanie dozwolone | W2; G 74–77 | 06 §8.2 |
| Podprogramy | nagłówek `(wyniki) = n (arg)`; pusty argument `-[?]`; skala przechodzi do podprogramu | pusta lista wyników `( )=` lub `=`; pusty argument `.` | W2 196; G 198, 203 | 08 §8.1; 11 §3.6 |
| Funkcje jako argument | z wyjątkiem `MAX, MIN, MOD, ABS, SGN, (DIV, SKL,) ENT` | wszystkie z wyjątkami z Dodatku B | C1 49; W2 115; G 302 | 08 §8.1 |
| Nazwy funkcji języka | mniej funkcji (`TG`, `TNG`, `LOG` — niespójnie) | więcej, w tym dwuprecyzyjne, `SUM`, `ILN`, `CHR`, `BTM` **[DC i]** | C1/W2 Tablica 2; G 297–322 | 04 §4.1–4.3 |
| Rozdziały | `ROZDZIAŁ : n` (≤ 99999), `KONIEC ROZDZIAŁU` osobna deklaracja; rozdziały trzymane na bębnie | `ROZDZIAL`, numer 0–32000; `KONIEC ROZDZIALU` pomijany; nic między rozdziałami **[DC e, h]** | W2 113–124, 189; G 212–216, 327 | 05 §10; 08 §8.1 |
| Bęben | jednostka: słowo długie, każda informacja 1 miejsce; `a` liczba lub zmienna | jednostka: słowo krótkie; adres ułamkowych ×2 **[DC j]**; `a` wyrażenie całkowite | W2 152–154; G 152, 327 | 09 §1.6 |
| Taśmy magnetyczne | brak zdań | `OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN`, funkcje `CHR`, `BTM` | G 325, 330–331 | 09 §2; 11 §3.6 |
| Wejście/wyjście | stała taśma pięciokanałowa, dalekopis | symboliczne `SEL`/`DOL`/`ODL`, SO141 | C1 12–15; G 109, 309–313 | 07 §1.4, §6 |
| Rejestr kluczy | 36 | 24 (0–23) **[DC d]** | G 326 | 05 §11 |
| Wstawki SAS | SAS ZAM-2 | inny SAS, niezgodny **[DC a]** | G 326 | 13 (planowany) |
| Czołówka / system | brak czołówki, ubogi system | czołówka systemu i translatora przed programem **[DC e]** | G 325–326 | 10 (planowany); 11 §3.6 |
| Przypisanie wielokrotne `A(=I,…)=B`, `F( )=a` | brak w gramatyce | jest | G 99, 207, 328 | 05 §11; 11 §3.6 |
| `STOP` | `STOP α`, zatrzymanie, START wznawia | `STOP [:] e`, kończy program | W2; G 107–108 | 05 §11 |

**Sprzeczności wewnątrz źródeł, istotne dla tej tabeli:**

- **Wiązanie minusa i priorytet `+`/`-`.** W ZAM-41 (G 56–58) `-` stoi wyżej niż `+`, a znak jednoargumentowy obejmuje całe wyrażenie (`-2-3` = 1). W ZAM-2 lista mocy C1/W2 też rozdziela `-` i `+`, ale gramatyka W2 (def. 27) daje **jeden** poziom i wiąże znak z pierwszym ilorazem (`-2-4` = −6) `[sprzeczność]` → [04](04-wyrazenia.md) §2.4 i pytania 2, 6. Różnica wartości występuje tylko przy nadmiarze lub utracie dokładności, nie w idealnej arytmetyce `[wniosek]`.
- **Pewność danych o ZAM-2 w rozdz. 08, 09:** rozdz. 5 W2 i rozdz. 4 C1 (podprogramy, bęben w C1) są dostępne tylko w niepełnych notatkach.

---

## 4. Zgodność wstecz

**Co mówi G.** Zdanie końcowe Dodatku C: „większość programów napisanych w języku SAKO dla maszyny ZAM-2 daje się przystosować do pracy na maszynie ZAM-41, bez potrzeby analizy treści programu, postępując według formalnych reguł” [G 327] `[pewne]`. Nie jest to więc zgodność binarna: program ZAM-2 **nie** uruchomi się bez zmian (brak czołówki, KW6, bęben, pewne zdania), ale adaptacja jest mechaniczna.

**Przekształcenia formalne (ZAM-2 → ZAM-41)** wynikające z Dodatku C:

1. Dopisać czołówkę systemu i translatora; usunąć wszystko między rozdziałami poza komentarzem [DC e].
2. Zdania skali (`SKALA …`, `USTAW SKALE …`, `ZWIEKSZ SKALE …`) można zostawić — są pomijane; usunąć `SKL(.)` [DC g].
3. `KONIEC ROZDZIALU` można zostawić (pomijane) [DC h].
4. Zmienić nazwy podprogramów i funkcji definiowanych kolidujące z nowymi funkcjami języka [DC i].
5. Adresy bębna dla danych wyłącznie ułamkowych podwoić (`I+I`, `2◊I`); mieszane typy: ręcznie [DC j].
6. Przerobić programy analizujące teksty (kody Ferranti → KW6) [DC b].
7. Wstawki SAS napisać od nowa [DC a].
8. Sprawdzić operacje logiczne i przesunięcia (maski oktalne 12 cyfr → 16 cyfr, rotacje modulo 24/48), numery kluczy ≥ 24 i liczenie wierszy `TEKST WIERSZY` [DC c, d, f].

**Czego unikać, by program działał w obu dialektach** `[wniosek]` (z porównania §3, nie z Dodatku C):

- Konstrukcji `-2-3` i `a+b-c` bez nawiasów (wyniki zależą od dialektu) — pisać `(-2)-3`, `(a+b)-c` lub `a+(b-c)`. Znak jednoargumentowy tylko na początku wyrażenia lub w nawiasach, `A/(-B)` — to jest zgodne z G, SB, C1 i W2 ([04](04-wyrazenia.md) §1.3).
- `0*0`, ujemnej lub zerowej podstawy potęgi, ułamkowej podstawy ≤ 0.
- Zależności wyniku od zaokrąglenia/skal (stały vs zmienny przecinek), porównań `=` liczb ułamkowych, literałów ułamkowych `E`, literałów całkowitych > 99999 i zakresów > 131071.
- Mnożenia zapisanego `x` (kolizja ze zmienną `X`), relacji innych niż `>`, `=`; `K)` jako komentarza (`:` tylko ZAM-41).
- `DRUKUJ` z trzema parametrami, polem zbyt małym (ZAM-2: stop), postacią wykładniczą; wierszy dłuższych niż 69 znaków wydruku.
- Wartości domyślnych/skal przekazywanych do podprogramów; przypisania wielokrotnego; `STOP α`-wznowienia.
- Zdań taśmowych, `STRONA`, `BIBLIOTEKA`, `PRZESTAW` (tylko ZAM-41) i wstawek SAS.

---

## 5. Konsekwencje dla interpretera: przełączniki dialektu `[wniosek]`

Interpreter „SAKO ZAM-41” jest głównym celem; tryb ZAM-2 jest opcjonalny. Parametr `dialect=ZAM41|ZAM2` powinien sterować co najmniej:

| Przełącznik | ZAM41 | ZAM2 | Rozdz. |
|---|---|---|---|
| `fraction` | zmiennoprzecinkowy 48 b, mantysa 38 b | stały przecinek 35 b ze skalą (stan globalny skali) | 03 |
| `int_range` | ±8 388 607 | ≤ 131071 (literał ≤ 5 cyfr) | 03 |
| `scale_stmts` | pomijaj (komentarz); `SKL` błąd | wykonuj; `SKL` dozwolone | 03, 06 |
| `unary_minus` | obejmuje całe wyrażenie (G 56–57) | wiąże pierwszy iloraz (W2 def. 27) | 04 §2.4a |
| `plus_minus_levels` | `-` wyżej niż `+` | jeden poziom | 04 §2.4b |
| `mul_sign` | `◊`, opcjonalnie `x`, `×`; `*` potęga | `×`, `x`, `*` | 02, 04 |
| `zero_pow_zero` | `0*0` = 1 | błąd | 03 |
| `round_frac_to_int` | zaokrąglenie do całości, potem obcięcie | zaokrąglenie (szczegóły niepodane) | 03 |
| `overflow` | wskaźnik całkowity + osobne błędy zmiennoprzecinkowe | jeden wskaźnik | 03, 05 |
| `relations` | `>`/`]`, `=`; zero=zero (`>` fałsz, `=` prawda); typy mieszane | `>`, `=`; porównanie przez `A-B` | 04 §6 |
| `word_bits` | 24/48 (oktalnie ≤ 8/16 cyfr) | 18/36 (6/12 cyfr) | 04 §5 |
| `keys` | 24 klucze | 36 kluczy | 05 |
| `char_code`, `eol` | KW6, LF | Ferranti/dalekopis, CR | 02 |
| `line_limit` | 120 znaków istotnych (błąd 1) | brak limitu źródła; wydruk 69 | 02, 07 |
| `comment_markers` | `K)`, `:` | `K)` | 02 |
| `print_format` | `(a1[,a2[,a3]])`, `+`/spacja, `E±dd`, `STRONA`, pole za małe → minimalny wydruk | `(I[.J])`, pole za małe → zatrzymanie, bez wykładniczej | 07 |
| `drum_unit` | słowo krótkie (ułamkowa = 2 miejsca) | słowo długie (1 miejsce na wszystko) | 09 |
| `tapes` | `OTWORZ` … `ZMIEN`, `CHR`, `BTM` włączone | błąd translatora | 09 |
| `chapters` | numer ≤ 32000; `KONIEC ROZDZIALU` pomijany; nic między rozdziałami | numer ≤ 99999; `KONIEC ROZDZIAŁU` wymagane przy niezależnym tłumaczeniu | 05, 08 |
| `functions_set` | pełny Dodatek B | podzbiór (`TG`/`TNG`; bez dwuprecyzyjnych, `CHR`, `SUM`, `ILN`) | 04 |
| `header` | wymagana czołówka | brak | 10 |
| `sas_inserts` | niezgodny SAS ZAM-41 | SAS ZAM-2 (poza zakresem) | 13 |
| `multi_assign`, `F()=` | dozwolone | błąd | 05 |

Zasada: wszystko, co nie jest w tabeli, interpretować jak ZAM-41. Przełączniki zależne od niepodanych w źródłach szczegółów (zaokrąglenie ZAM-2, kolejność `+`/`-`) powinny mieć wartość domyślną z ZAM-41 i być konfigurowalne.

---

## 6. Pytania otwarte (zbiorczo)

Wybór najważniejszych; pełne listy w rozdziałach.

1. **Wiązanie minusa i priorytet `-`/`+` w ZAM-2** (lista mocy vs gramatyka W2) — [04](04-wyrazenia.md) pyt. 2, 6; [11](11-gramatyka.md) pyt. 11. Czy różnica jest rzeczywista, czy to inne sformalizowanie tego samego translatora? Brak źródła z wartością liczbową.
2. **Zero ze znakiem w ZAM-2** w `GDY` i zachowanie `A*B` dla ujemnego `B` — [04](04-wyrazenia.md) pyt. 7, 8.
3. **Wartość po nadmiarze całkowitym, zaokrąglanie ujemnych, tryb zaokrąglania mantysy ZAM-41** — [03](03-liczby-i-arytmetyka.md) pyt. 1–3.
4. **Zakres literału całkowitego ZAM-2** (5 cyfr vs 131071) i SB (7 cyfr) vs G (8 388 607) — [03](03-liczby-i-arytmetyka.md) pyt. 9, 10.
5. **Skale ZAM-2:** czy `USTAW SKALE` to stan globalny wykonania? — [03](03-liczby-i-arytmetyka.md) pyt. 14. Brak pełnych źródeł (notatki C1/W2).
6. **Limit wiersza ZAM-41:** 120 (G) czy 128 (SB); brak limitu ZAM-2 — [02](02-leksyka-znaki-kody.md) pyt. 1.
7. **Granica komentarza w danych (`=`, `:`, NL)** — [02](02-leksyka-znaki-kody.md) pyt. 4.
8. **Kolizja mnożenia `x` ze zmienną `X`** w ZAM-2 — [11](11-gramatyka.md) pyt. 7.
9. **Dodatek C a mieszane typy w adresach bębna:** „sprawa jest nieco bardziej skomplikowana”, bez reguły — [09](09-beben-tasmy.md) pyt. 7.
10. **`OD α` w `POWTORZ` ZAM-2:** nieistotne czy istotne w regule skoków? — [05](05-zdania.md) P5 `[sprzeczność]`.
11. **Zakres numerów kluczy, który koniec rejestru to klucz 0** — [05](05-zdania.md) P8.
12. **`WROC` w gramatyce W2, dokładne definicje 2, 3, 8, 39** — [08](08-podprogramy-i-rozdzialy.md) pyt. 10; [11](11-gramatyka.md) pyt. 2–5.
13. **Pełne reguły ZAM-2 dla podprogramów, bębna i rozdziałów** — brak w dostępnych źródłach W2 rozdz. 5 (PDF 156–171) i C1 rozdz. 4 — [08](08-podprogramy-i-rozdzialy.md) pyt. 11.
14. **Co robi ZAM-2 przy zbyt małym polu `DRUKUJ`** (stop z błędem, bez kodu) — [07](07-wejscie-wyjscie.md) pyt. 21.
15. **Czy lista (a)–(j) Dodatku C jest wyczerpująca** dla różnic semantycznych: nie wymienia liczb, priorytetów, `0*0`, zaokrąglenia, `DRUKUJ` — te różnice pochodzą z porównania opisów `[wniosek]` ([07](07-wejscie-wyjscie.md) §6, [03](03-liczby-i-arytmetyka.md) §9.1).
