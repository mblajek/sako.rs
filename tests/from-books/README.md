# Testy z podręczników

Programy i zdania SAKO (dialekt ZAM-41) z podręczników historycznych, razem z danymi i oczekiwanymi wydrukami. Każdy plik `*.sako.md` to jeden test albo zestaw powiązanych przypadków. Jednocześnie jest czytelnym dokumentem Markdown.

Kod przepisano z druku znak w znak, z literówkami źródła; opisuje je sekcja „Uwagi”. Skróty źródeł (G, JL, SB) i numery stron PDF objaśnia [docs/sako/zrodla.md](../../docs/sako/zrodla.md).

## Katalogi

| Katalog | Zawartość |
|---|---|
| [programy/](programy/) | pełne programy z danymi i wydrukami; JL ma wydruki z prawdziwej maszyny ZAM-41 |
| [drukuj/](drukuj/) | `DRUKUJ` liczb całkowitych, stało- i zmiennoprzecinkowych, `DRUKUJ OKTALNIE` |
| [tekst/](tekst/) | `TEKST`, `TEKST WIERSZY`, `SPACJA`, `LINIA`, `STRONA`, `DRUKUJ WIERSZ` |
| [wejscie/](wejscie/) | `CZYTAJ`, `CZYTAJ WIERSZ`, `CZYTAJ OKTALNIE`, postać danych |
| [wyrazenia/](wyrazenia/) | wyrażenia arytmetyczne, typy, funkcje |
| [logiczne/](logiczne/) | wyrażenia i przypisania logiczne |
| [sterowanie/](sterowanie/) | `GDY`, `SKOCZ`, `SKOCZ WEDLUG`, `POWTORZ` |
| [deklaracje/](deklaracje/) | `CALKOWITE`, `BLOK`, `TABLICA`, `STRUKTURA` |
| [podprogramy/](podprogramy/) | podprogramy, `PODSTAW`, rozdziały, bęben |
| [system/](system/) | czołówka, komunikaty translatora, post mortem |

## Format pliku

````
# Tytuł testu

źródło: JL 110–111
wynik: maszynowy
porównanie: spacje-luźne

Dowolny opis w Markdown.

## Kod
```
...program SAKO...
```

## Dane
```
...dane dla CZYTAJ...
```

## Wynik
```
...oczekiwany wydruk...
```

## Uwagi
Literówki źródła, niepewne odczyty.
````

### Metadane

Metadane to wiersze `klucz: wartość` zaraz pod tytułem, do pierwszego pustego wiersza.

| Klucz | Wartości | Domyślnie |
|---|---|---|
| `źródło` | odsyłacz, np. `G 112`, `JL 110–111` | brak |
| `wynik` | `maszynowy` (wydruk prawdziwej maszyny) / `w tekście` (podany w podręczniku) / `obliczony` (policzony przez nas z reguł) / `brak` | brak |
| `porównanie` | `ścisłe` / `spacje-luźne` | `ścisłe` |
| `dialekt` | `ZAM-41` / `ZAM-2` | `ZAM-41` |
| `pomiń` | powód, np. literówka w druku uniemożliwiająca tłumaczenie | brak |

Przy `porównanie: spacje-luźne` ciągi spacji liczą się jak jedna, a spacje na początku i końcu wiersza się pomija. Używa się tego dla wydruków odczytanych ze skośnych skanów, gdzie odstępy są przybliżone.

### Wydruki maszynowe JL w harnessie

Plik `## Wynik`, który zawiera wiersz `ZAM 41 - SO …`, to pełny wydruk maszyny (nagłówek systemu,
wydruk programu, od pierwszego wiersza `====` przyczyna zakończenia, słownik etykiet i POST MORTEM).
Harness (`crates/sako/tests/from_books.rs`) porównuje tylko wydruk programu: wiersze między
`SUPERVISOR = …` a pierwszym `====`, bez wiersza tytułu (`TYTUL`) i bez bloku `OPIS ROZDZIALU`
(`OPISZ PROGRAM`) do wiersza `WYMAGANY BEBEN`. Dodatkowa reguła luźna: puste wiersze pomija się
po obu stronach (na brzegach i w środku, bo liczba wierszy `|` w transkrypcji nie odpowiada
`LINIA n` programu), usuwa się znak `STRONA`, a litery porównuje się bez rozróżniania wielkości
i ogonków (drukarka maszyny ma tylko wielkie litery KW6).

### Sekcje i przypadki

- **Rodzaje sekcji:**
  - `## Kod`, `## Dane`, `## Wynik`, `## Błąd` zawierają po jednym bloku kodu.
  - Tekst między nagłówkiem a blokiem to opis.
  - Tekst po otwierających backtickach jest pomijany, więc nie trzeba pisać `sako`.
  - Jeśli treść zawiera ```` ``` ````, blok otwiera się czterema backtickami.
- **Numery przypadków:** za nazwą sekcji może stać zbiór numerów: `## Kod 1-2`, `## Dane 1`, `## Wynik 1,3`, `## Wynik 2-4,6`. Sekcja bez numerów dotyczy wszystkich przypadków.
- **Liczba przypadków:** N to największy numer w pliku, a gdy numerów nie ma, N = 1. Dla każdego n od 1 do N:
  - musi być **dokładnie jedna** pasująca sekcja Kod;
  - może być **najwyżej jedna** sekcja Dane;
  - może być **najwyżej jedna** sekcja Wynik **albo** Błąd.

  Dwie pasujące sekcje tego samego rodzaju to błąd pliku, a nie test, który nie przechodzi.
- **Wiele przypadków w jednym pliku** pozwala sprawdzić ten sam kod z różnymi danymi (`## Kod` i `## Dane 1`, `## Dane 2`) albo różny kod z tymi samymi danymi.
- **Brak sekcji Wynik i Błąd** znaczy, że przypadek sprawdza tylko, czy program się tłumaczy. Jeśli są dane albo program ich nie potrzebuje, sprawdza też, czy się wykonuje bez błędu.
- **`## Błąd`** zawiera kod błędu: `G:61` (błąd translacji, Dodatek G) albo `H:ZZ` (błąd wykonania, Dodatek H). Gdy źródło kodu nie podaje, wystarczy słowny opis, a test sprawdza tylko, że błąd wystąpił.
- **`## Uwagi`** i każdy inny nagłówek nie mają znaczenia dla testu.

### Spacje na końcu wiersza: znak `|`

W każdym bloku: jeśli wiersz kończy się znakiem `|`, zjada się **dokładnie jeden** `|`. Pozwala to zapisać:

| Zapis | Znaczenie |
|---|---|
| ` +2.50  |` | wiersz ` +2.50  ` ze spacjami na końcu |
| `|` | pusty wiersz, potrzebny na końcu wydruku, np. po `LINIA` |
| `ABC||` | wiersz `ABC|` |

Kod znaków KW6 maszyny ZAM-41 nie ma znaku `|` ([docs/sako/02-leksyka-znaki-kody.md](../../docs/sako/02-leksyka-znaki-kody.md)), więc w prawdziwym wydruku `|` nie występuje. Puste wiersze na końcu bloku bez `|` się pomija.
