# 01. Przegląd języka SAKO (dialekt ZAM-41)

Chcesz pisać programy, a nie czytać specyfikację? Zacznij od [przewodnika programisty](00-przewodnik.md).

Wejście do dokumentacji dla programisty, który chce zrozumieć SAKO i napisać interpreter. Rozdział jest streszczeniem: nie powtarza dowodów, tylko wskazuje, gdzie je znaleźć. Konwencje oznaczeń (`[pewne]`, `[wniosek]`, `[sprzeczność]`, odsyłacze `[G 61]`) są w [../README.md](README.md), identyfikatory źródeł w [zrodla.md](zrodla.md). Opisujemy **ZAM-41** (słowo 24-bitowe, lata 1970–72). Dialekt ZAM-2 jest tylko wspomniany. Mińsk-22 pomijamy.

## 1. Czym jest SAKO

SAKO (System Automatycznego KOdowania) to polski język wysokiego poziomu z lat 1959–1972, opracowany w Zakładzie (później Instytucie) Maszyn Matematycznych PAN pod kierunkiem Leona Łukaszewicza. Pierwotnie powstał dla maszyn XYZ i ZAM-2, potem dla seryjnych maszyn rodziny ZAM (ZAM-21, ZAM-41). Ludzi, maszyny i daty opisuje [../historia.md](historia.md).

Poziomem przypomina wczesny FORTRAN albo ALGOL 60 bez bloków: program to ciąg krótkich zdań (po jednym w wierszu), z wyrażeniami arytmetycznymi, indeksowanymi blokami, pętlą `POWTORZ`, skokami do etykiet i podprogramami. Nie ma typów łańcuchowych, rekordów, rekurencji ani stosu wywołań. Jest za to ścisła kontrola nad formatem wydruku (`DRUKUJ (5.3)`), dane liczbowe czytane z taśmy oraz możliwość wstawienia kodu w asemblerze SAS ([13-wstawki-sas.md](13-wstawki-sas.md)).

Program uruchamia się razem z krótką **czołówką** dla systemu i translatora (`p:sako,program,zako;`, `translacja`, ...), po której następuje tekst SAKO, a po nim `KONIEC` i dane ([10-system-translator.md](10-system-translator.md)). Translator generuje kod maszynowy; interpreter ma odtworzyć jego zachowanie.

## 2. Program w pigułce

Przykład 2 z podręcznika Junga i Lewandowskiego, zapisany i wydrukowany na prawdziwym ZAM-41 w maju 1972 [JL 110–111]. Pliki: [tests/from-books/programy/jl-110-przyklad02.sako.md](../../tests/from-books/programy/jl-110-przyklad02.sako.md) (kod, dane i wydruk w jednym pliku). Program czyta N trójek liczb `a, b, c`, liczy `z = a·b/c` i drukuje wyniki.

**Małe litery.** Programy w JL są wydrukowane małymi literami, a G i SB piszą je wielkimi, np. `DRUKUJ (5.2) : Y`. Kod wewnętrzny KW6 ma jeden rodzaj liter, a drukarka maszyny drukuje tylko wielkie, dlatego wydruk poniżej jest wielkimi [02 §1, §7]. Wielkość liter w tekście programu nie ma więc znaczenia [wniosek]. Przykład zostawiono w postaci z druku.

```
p:sako,program,zako;            (1)
wy:0=pdw(dx,ddx1);              (2)
t:przyklad nr 2.                (3)
chowaj slowniki                 (4)
post mortem:60                  (5)
translacja                      (6)
rozdzial:0                      (7)
calkowite:n,k                   (8)
blok(0):n,a,b,c                 (9)
blok(999):z                     (10)
111a)k=0                        (11)
czytaj:n                        (12)
n=n-1                           (13)
17)czytaj:a,b,c                 (14)
z(k)=a◊b/c                      (15)
k=k+1                           (16)
gdy k]n:11,inaczej 17           (17)
11)strona                       (18)
tekst wierszy 1:                (19)
w a r t o s c i   z b i o r u   z   (20)
linia 3                         (21)
*1)drukuj(5.3):z(k)             (22)
linia                           (23)
powtorz od 1:k=0(1)n            (24)
stop 111a                       (25)
koniec:0                        (26)
dane: 3  4.1 5 3.1  1.2 5.02 3.5  1 2.5 3     (27)
```

Dane (wiersz 27 to uproszczenie: w druku dane stoją w osobnych wierszach po słowie `dane`, sekcja Dane testu zawiera same liczby). Wydruk (spacje w wydrukach maszynowych są tylko przybliżone, patrz [tests/from-books/README.md](../../tests/from-books/README.md)):

```
 W A R T O S C I   Z B I O R U   Z

              +6.613
              +1.721
              +0.833
 PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 111A W ROZDZIALE 0 ...
```

Objaśnienie wiersz po wierszu:

| Wiersz | Znaczenie | Rozdział |
|---|---|---|
| 1–3 | Czołówka systemu: wywołanie SAKO, urządzenia, tytuł wydruku. To nie jest SAKO, tylko język czołówki. | [10 §1–2](10-system-translator.md) |
| 4–5 | Dyrektywy translatora: zachowaj słowniki nazw i etykiet, po zakończeniu wypisz zawartość pamięci (`POST MORTEM`, szerokość 60). | [10 §2.2, §3.4](10-system-translator.md) |
| 6 | Koniec czołówki: od następnego wiersza zaczyna się program SAKO. | [10 §2](10-system-translator.md) |
| 7 | `ROZDZIAL: 0`: program składa się z rozdziałów, numer 0 jest startowy. | [08 §6](08-podprogramy-i-rozdzialy.md) |
| 8 | `CALKOWITE`: `n`, `k` są całkowite. Wszystko, co nie wymienione, jest ułamkowe (`a`, `b`, `c`, `z`). | [06 §2](06-deklaracje-i-pamiec.md) |
| 9–10 | `BLOK (0)` rezerwuje 1 element (indeksy 0…0), czyli zmienne proste. `BLOK (999)` to 1000 elementów `z(0)…z(999)`. | [06 §3](06-deklaracje-i-pamiec.md) |
| 11 | Etykieta `111A` (4 znaki znaczące, po etykiecie `)`) i przypisanie `k = 0`. | [02 §4](02-leksyka-znaki-kody.md), [05 §2](05-zdania.md) |
| 12 | `CZYTAJ`: pierwsza liczba danych (3) trafia do `n`. | [07 §4](07-wejscie-wyjscie.md) |
| 13 | `n = n-1`, czyli 2. | [05 §2](05-zdania.md) |
| 14–17 | Pętla zrobiona skokiem: czytaj trójkę, policz `z(k)`, `k=k+1`. `GDY k > n : 11, INACZEJ 17`. Znak `]` znaczy w ZAM-41 to samo co `>`. Test jest ścisły: dla n=2 czytane są trzy trójki (k=0,1,2), a wydruk ma trzy wartości. | [05 §4](05-zdania.md) |
| 18–21 | `STRONA`, `TEKST WIERSZY 1` (jeden następny wiersz to tekst do wydruku), `LINIA 3` (trzy wiersze odstępu). Wielkie litery w wydruku: translator nie rozróżnia wielkości liter w programie, a drukarka drukuje tylko wielkie. | [07 §3](07-wejscie-wyjscie.md) |
| 22–24 | Pętla `POWTORZ`: wskaźnik zasięgu `*` (gwiazdka) stoi przed etykietą w wierszu 22, `POWTORZ OD 1: k = 0 (1) n` w wierszu 24 kończy zasięg. Ciało (22–23) wykonuje się dla k = 0, 1, 2. `DRUKUJ (5.3)` to pole 5 cyfr przed i 3 po przecinku, wynik `+6.613`. | [05 §6](05-zdania.md), [07 §2](07-wejscie-wyjscie.md) |
| 25 | `STOP 111A`: koniec pracy z komunikatem o etykiecie. | [05 §9](05-zdania.md) |
| 26 | `KONIEC: 0`: ostatnie zdanie programu, parametr = rozdział startowy. | [05 §10](05-zdania.md) |
| 27 | Dane dla `CZYTAJ`. | [07 §4](07-wejscie-wyjscie.md) |

Wartości zgodne z danymi: 4.1·5/3.1 = 6.613, 1.2·5.02/3.5 = 1.721, 1·2.5/3 = 0.833. Prostszy program (jeden `CZYTAJ`, jedno przypisanie, jeden `DRUKUJ`) to [jl-106-przyklad01](../../tests/from-books/programy/jl-106-przyklad01.sako.md). Pełny korpus: [tests/from-books/README.md](../../tests/from-books/README.md).

## 3. Model danych w skrócie

- **Słowo** ZAM-41 ma 24 bity, bit 0 to znak, reszta to moduł (kod znak-moduł) [03 §1](03-liczby-i-arytmetyka.md).
- **Całkowite**: 1 słowo, 23 bity modułu, zakres −8 388 607…8 388 607. Przekroczenie zakresu ustawia wskaźnik nadmiaru (`GDY BYL NADMIAR`) [03 §2, §7](03-liczby-i-arytmetyka.md).
- **Ułamkowe**: 2 słowa (48 bitów), zmiennoprzecinkowe. To typ domyślny: zmienna prosta jest ułamkowa, chyba że wymieniono ją w `CALKOWITE` [06 §1.6](06-deklaracje-i-pamiec.md), [03 §3](03-liczby-i-arytmetyka.md). Dokładne bity mantysy i zaokrąglanie to otwarte pytania ([../pytania-otwarte.md](pytania-otwarte.md) §1).
- **Oktalne i bulowskie**: słowa 24 lub 48 bitów, zapis cyframi ósemkowymi, działania przez operatory bitowe [03 §4](03-liczby-i-arytmetyka.md), [04 §5](04-wyrazenia.md).
- **Bloki**: `BLOK (n) : A` ma **n+1** elementów `A(0)…A(n)`; wielowymiarowe układane wierszami; zmienna prosta o nazwie bloku to jego element zerowy. Zakresy indeksów **nie są kontrolowane** w czasie pracy [06 §3](06-deklaracje-i-pamiec.md). Są też `TABLICA` (dane wpisane w programie) i `STRUKTURA` (zmiana wymiarów) [06 §4–5](06-deklaracje-i-pamiec.md).
- **Zakres ważności**: program główny i każdy podprogram mają **własne** nazwy i deklaracje; nie ma zmiennych globalnych. Wspólne są tylko nazwy podprogramów i funkcji, a dane przekazuje się argumentami (blok przez nazwę) [06 §1.4](06-deklaracje-i-pamiec.md), [08 §4](08-podprogramy-i-rozdzialy.md).
- **Pamięć pomocnicza**: bęben i taśmy magnetyczne ([09-beben-tasmy.md](09-beben-tasmy.md)).

## 4. Ściąga składni

### 4.1. Zdania ZAM-41 (G Dodatek D, PDF 328–334)

| Zdanie | Postać (skrót) | Rozdział |
|---|---|---|
| przypisanie | `A = wyr`, `A(i,j) = wyr`, `A(=I,=J) = wyr` (wiele elementów), `F(…) = wyr` | [05 §2](05-zdania.md) |
| skok | `SKOCZ DO [:] e` | [05 §3](05-zdania.md) |
| skok wielokrotny | `SKOCZ WEDLUG a : e0, e1, …, en` (lista może być przeniesiona `,-`) | [05 §5](05-zdania.md) |
| warunek | `GDY a > b : e1, INACZEJ e2`; `GDY a = b : …` (`]` = `>`; obie etykiety obowiązkowe, może być `NASTEPNY`) | [05 §4](05-zdania.md) |
| nadmiar, klucze | `GDY BYL NADMIAR : e1, INACZEJ e2`; `GDY KLUCZ n : e1, INACZEJ e2` (klucze pulpitu 0–23) | [05 §7–8](05-zdania.md) |
| pętla | `*) … POWTORZ [OD e] : i = j (k) l` | [05 §6](05-zdania.md) |
| zatrzymanie | `STOP [:] e` | [05 §9](05-zdania.md) |
| koniec programu | `KONIEC [: n]` | [05 §10](05-zdania.md) |
| deklaracje | `CALKOWITE : lista`; `BLOK (n,…) : lista` | [06 §2–3](06-deklaracje-i-pamiec.md) |
| dane w programie | `TABLICA`, `TABLICA OKTALNA`, `STRUKTURA` | [06 §4–5](06-deklaracje-i-pamiec.md) |
| wejście | `CZYTAJ : lista` (`*A` czyta cały blok), `CZYTAJ WIERSZ`, `CZYTAJ OKTALNIE` | [07 §4](07-wejscie-wyjscie.md) |
| wyjście | `DRUKUJ (a1[,a2[,a3]]) : lista`, `DRUKUJ WIERSZ`, `DRUKUJ OKTALNIE`, `SPACJA n`, `LINIA n`, `STRONA`, `TEKST`, `TEKST WIERSZY n` | [07 §2–3](07-wejscie-wyjscie.md) |
| podprogramy | `PODPROGRAM : (wyniki) = nazwa (argumenty)`, wywołanie `(wyn) = nazwa (arg)`, `PODSTAW`, `WROC` | [08 §2–4](08-podprogramy-i-rozdzialy.md) |
| rozdziały | `ROZDZIAL : n`, `IDZ DO ROZDZIALU : n` | [08 §6](08-podprogramy-i-rozdzialy.md) |
| bęben, taśmy | `PISZ NA BEBEN OD`, `CZYTAJ Z BEBNA OD`, `OTWORZ`, `ZAPISZ`, `ZAMKNIJ`, `ZNAJDZ`, `POSUN`, `POBIERZ`, `ZMIEN` | [09](09-beben-tasmy.md) |
| wstawki | `JEZYK SAS … JEZYK SAKO`, `BIBLIOTEKA`, `PRZESTAW` | [13](13-wstawki-sas.md) |
| komentarz | `K) tekst` albo `: tekst` (cały wiersz) | [02 §5](02-leksyka-znaki-kody.md) |

Zwroty nie są słowami zastrzeżonymi: o rodzaju zdania decyduje składnia [02 §6](02-leksyka-znaki-kody.md). Formalna gramatyka: [11-gramatyka.md](11-gramatyka.md).

### 4.2. Wyrażenia

Kolejność działań wg G, od najsilniejszego [04 §2](04-wyrazenia.md):

| Poziom | Operator | Uwagi |
|---|---|---|
| 1 | funkcje, zmienne indeksowane, nawiasy | wartość liczona najpierw |
| 2 | `*` potęga | lewostronna: `A*B*2` = `(A^B)^2` |
| 3 | `◊` mnożenie | w druku także `x` |
| 4 | `/` dzielenie | **niżej niż mnożenie**: `A◊B/C◊D` = `(A◊B)/(C◊D)` |
| 5 | `-` odejmowanie | **wyżej niż dodawanie**: `7-3+8-4` = `(7-3)+(8-4)` |
| 6 | `+` dodawanie | |

- Znak jednoargumentowy nie jest działaniem w hierarchii, tylko opisuje **całe wyrażenie**, które po nim stoi. Wolno go pisać tylko na początku wyrażenia lub w nawiasie. Stąd w ZAM-41 `-2-3` oznacza `-(2-3)` = 1, a `-A+B` oznacza `-(A+B)`. Chcąc uzyskać `(-2)-3`, trzeba dać nawiasy. Napisy `2◊-3`, `A/-B` są błędne [04 §1.3, §2.4](04-wyrazenia.md) (G 56–57, `[jedno źródło]`).
- Podręcznik JL podaje inną hierarchię (`◊` i `/` na jednym poziomie, `-` i `+` na jednym), ale G opisuje translator formalnie, więc przyjmujemy G [04 §2.1](04-wyrazenia.md) `[sprzeczność]`.
- Relacje w `GDY`: tylko `>` (`]`) i `=`. Nie ma `<`, `≤`, `≥`, `≠`.
- Wyrażenia bulowskie (`I [ A + B`, `C ◊ E`, przesunięcia `*`) działają na słowach oktalnych [04 §5](04-wyrazenia.md).
- Funkcje standardowe (`SIN`, `ABS`, `ENT`, `MOD`, `PWK`, ...): [04 §4](04-wyrazenia.md).

### 4.3. Komentarze, etykiety, gwiazdki

- **Komentarz**: cały wiersz zaczynający się od `K)` lub `:`. W danych `CZYTAJ` i `TABLICA` komentarzem jest tekst od litery do `=`, `:` lub końca wiersza [02 §5](02-leksyka-znaki-kody.md).
- **Etykieta**: ciąg liter i cyfr zaczynający się **od cyfry**, znaczące są pierwsze 4 znaki, po etykiecie zawsze `)` (`1A)`, `111A)`). Stoi z lewej strony zdania lub w wierszu osobno. `NASTEPNY` zastępuje etykietę następnego zdania [02 §4](02-leksyka-znaki-kody.md).
- **Gwiazdki `POWTORZ`**: wskaźnik zasięgu `*)` stoi **przed** zdaniem `POWTORZ` i zastępuje przypisanie `i = j`. `* * *)` to skrót od `*) *) *)`, a `*1)` to `1)*)`. Liczba gwiazdek musi równać się liczbie `POWTORZ`, parowanie jest pozycyjne (jak nawiasy), a numer w `POWTORZ OD e` nic nie znaczy [05 §6.2](05-zdania.md).
- **Przenoszenie listy**: wiersz zakończony `,-` jest kontynuowany w następnym. Wiersz ma najwyżej 120 znaków istotnych, dwa zdania w jednym wierszu są błędem [02 §2](02-leksyka-znaki-kody.md).

## 5. Pułapki dla współczesnego programisty

1. **Priorytety są nietypowe**: `/` jest słabsze niż `◊`, a `+` słabsze niż `-`. `A◊B/C◊D` to `(A◊B)/(C◊D)`, a `7-3+8-4` to `(7-3)+(8-4)`. [04 §2](04-wyrazenia.md)
2. **Minus jednoargumentowy obejmuje całe wyrażenie**: `-2-3` = `-(2-3)`; w środku wyrażenia trzeba pisać `(-B)`. [04 §1.3, §2.4](04-wyrazenia.md)
3. **`/` zawsze daje wynik ułamkowy**, nawet dla dwóch całkowitych (`4/2` = `2.0`). Dzielenie całkowite to funkcje `DIV` i `MOD`. [03 §6.1](03-liczby-i-arytmetyka.md)
4. **Przypisanie ułamkowe → całkowite zaokrągla** (`I = 7.5` daje 8), nie obcina. Obcinanie to `ENT`. Dla liczb ujemnych źródła milczą. [03 §6.3](03-liczby-i-arytmetyka.md)
5. **`POWTORZ` wykonuje ciało co najmniej raz**, bo warunek jest sprawdzany po ciele, a pętla kończy się, gdy `i = l` (dla ułamków: gdy `|k/2| > |i-l|`, więc `i` może nie dojść do `l`). Pętla `0 (1) -1` nie jest pusta. [05 §6.4](05-zdania.md)
6. **Parametry `POWTORZ` i wskaźnik `*)`**: `i = j` wykonuje wskaźnik, a nie samo zdanie `POWTORZ`; skok pod etykietę po `*)` omija inicjalizację. Wszystkie parametry pętli muszą być jednego typu. [05 §6.2, §6.5](05-zdania.md)
7. **Nazwy mają 4 znaczące znaki** (funkcje i podprogramy 3): `ALFABET` i `ALFA` to ta sama zmienna. Etykiety też 4. [06 §1.2](06-deklaracje-i-pamiec.md)
8. **Spacje są nieistotne** wszędzie poza tekstem, komentarzem i danymi: `ALF A`, `SKOCZDO`, `1 ALA` znaczą to samo co bez spacji. [02 §6](02-leksyka-znaki-kody.md)
9. **Brak kontroli indeksów**: indeks poza zakresem czyta lub niszczy sąsiednie zmienne, żaden błąd nie jest zgłaszany. `BLOK (n)` ma n+1 elementów. [06 §3.8](06-deklaracje-i-pamiec.md)
10. **Statyczne ramki, brak rekurencji**: każdy podprogram ma jeden zestaw komórek na argumenty i zmienne lokalne, więc wywołanie rekurencyjne nadpisałoby własne dane. Programy z druków są nierekurencyjne `[wniosek]`. [08 §4.8](08-podprogramy-i-rozdzialy.md)
11. **`SKOCZ WEDLUG a`** numeruje etykiety od 0; wartość poza listą daje wynik nieokreślony. [05 §5](05-zdania.md)
12. **`GDY` ma tylko `>` i `=`**, obie etykiety są obowiązkowe. Dla dwóch zer `>` jest fałszem, a `=` prawdą. Równość ułamków może nigdy nie zajść z powodu błędów zaokrągleń. W ZAM-41 znak `]` znaczy `>`, a nie „większe lub równe” (przykład powyżej czyta trzy trójki tylko przy ostrej nierówności). [05 §4](05-zdania.md)
13. **Nieistniejące zmienne istnieją**: pierwsze użycie zmiennej przydziela jej miejsce, bez wartości początkowej (zawartość przypadkowa). Brak deklaracji oznacza typ ułamkowy. [06 §1.6](06-deklaracje-i-pamiec.md)
14. **Brak zmiennych globalnych**: ten sam `BLOK` trzeba zadeklarować w każdym podprogramie i rozdziale, a nazwy formalne muszą się różnić od aktualnych. [06 §1.4](06-deklaracje-i-pamiec.md), [08 §6.6](08-podprogramy-i-rozdzialy.md)
15. **`DRUKUJ` ma parametry formatu, a typ liczby musi się zgadzać**: `(a1)` drukuje tylko całkowite, `(a1,a2)` i `(a1,a2,a3)` tylko ułamkowe (kropka `5.3` i przecinek `5,3` to to samo). Liczba, która nie mieści się w polu, jest drukowana w innej postaci. [07 §2](07-wejscie-wyjscie.md)
16. **Programy są pisane małymi i wielkimi literami, a polskie znaki nie występują w słowach kluczowych**: lekser ma nie rozróżniać wielkości liter. Mnożenie to `◊` (lub `x`), potęga `*`, gwiazdka pętli bywa drukowana jako `*` lub `?`. [02 §1, §6](02-leksyka-znaki-kody.md)
17. **Konwersja typów w `GDY` i przypisaniu jest niejawna**, ale nadmiar całkowity tylko zapala wskaźnik, a wartość zmiennej jest wtedy błędna. Sprawdza się go tylko przez `GDY BYL NADMIAR`. [03 §7](03-liczby-i-arytmetyka.md)

## 6. Mapa dokumentacji

| Plik | Zawartość |
|---|---|
| [../README.md](README.md) | konwencje dialektów, pewności i cytowania; spis treści |
| [zrodla.md](zrodla.md) | identyfikatory źródeł i zakresy źródeł |
| [../historia.md](historia.md) | ludzie, maszyny, wersje języka, oś czasu |
| [02-leksyka-znaki-kody.md](02-leksyka-znaki-kody.md) | alfabet, wiersze, zdania, etykiety, komentarze, kody znaków |
| [03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md) | reprezentacja liczb, typy, zaokrąglanie, nadmiar, dwuprecyzja |
| [04-wyrazenia.md](04-wyrazenia.md) | priorytety, funkcje standardowe, wyrażenia logiczne |
| [05-zdania.md](05-zdania.md) | przypisanie, skoki, `GDY`, `POWTORZ`, `STOP`, `KONIEC` |
| [06-deklaracje-i-pamiec.md](06-deklaracje-i-pamiec.md) | nazwy, `CALKOWITE`, `BLOK`, `TABLICA`, `STRUKTURA`, przydział pamięci |
| [07-wejscie-wyjscie.md](07-wejscie-wyjscie.md) | `DRUKUJ` i jego formaty, `CZYTAJ`, teksty, format danych |
| [08-podprogramy-i-rozdzialy.md](08-podprogramy-i-rozdzialy.md) | podprogramy, funkcje definiowane, rozdziały |
| [09-beben-tasmy.md](09-beben-tasmy.md) | bęben i taśmy magnetyczne |
| [10-system-translator.md](10-system-translator.md) | czołówka, dyrektywy, `POST MORTEM`, komunikaty błędów |
| [11-gramatyka.md](11-gramatyka.md) | gramatyka formalna (W2) i EBNF dla ZAM-41 |
| [12-dialekty.md](12-dialekty.md) | różnice ZAM-2 i ZAM-41 |
| [13-wstawki-sas.md](13-wstawki-sas.md) | wstawki w asemblerze SAS |
| [zam-41/architektura.md](../zam-41/architektura.md), [zam-41/rozkazy.md](../zam-41/rozkazy.md) | maszyna ZAM-41, rozkazy, wywołania systemu |
| [tests/from-books/README.md](../../tests/from-books/README.md) | korpus programów z wydrukami, podstawa testów |
| [../pytania-otwarte.md](pytania-otwarte.md) | zbiorcza lista niewiadomych i sprzeczności (priorytety P1–P3) |

**ZAM-2.** Dialekt dla maszyn XYZ i ZAM-2 ma słowo 36-bitowe, liczby stałoprzecinkowe ze skalami i trochę innych zdań (np. `SKALA`, `USTAW SKALE`); różnice zbiera [12-dialekty.md](12-dialekty.md).
