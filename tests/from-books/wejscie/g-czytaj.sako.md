# G-czytaj

źródło: G 131–135
wynik: w tekście
porównanie: ścisłe

`CZYTAJ` i `CZYTAJ WIERSZ` z G. Przypadek 1 sprawdza wykonanie, przypadki 2–5 są błędne.

## Kod 1
```
CZYTAJ : A,B
```

## Dane 1
```
B = 7.3
A = 1.2
```

„Niezależnie od komentarzy A otrzyma 7.3, B 1.2” [G 131]: błąd logiczny autora danych, nie błąd składni. Źródło nie podaje wydruku.

## Kod 2
```
BLOK (4) : A
CZYTAJ : * A
```

## Dane 2
```
1  2
3
4
*
```

## Błąd 2
```
za mało liczb dla wszystkich elementów (A ma 5)
```

## Kod 3
```
BLOK (3) : A,B
CZYTAJ : * A, * B
```

## Dane 3
```
1 2 3 4
1.1 1.2 1.3 1.4
*
```

## Błąd 3
```
brak gwiazdki po bloku A; dane B czytane do miejsc poza pamięć
```

## Kod 4
```
CZYTAJ WIERSZ : A
```

## Błąd 4
```
A ułamkowy
```

## Kod 5
```
CZYTAJ WIERSZ : *B
```

## Błąd 5
```
gwiazdka przed nazwą
```

## Uwagi
- Przypadek 3: w druku wiersz `1.1 1.2 1.3 1.4` z komentarzem „brak gwiazdki” [G 132–133].
- Pominięto (kontekstu nie da się odtworzyć): przykład z `CZYTAJ : A2, * I1, * A1, I2, A3, * B` (dane z komentarzami wielowierszowymi, rozkład [?] wg skanu, w druku `...`) [G 131]; przykład z danymi w jednym wierszu z `DANE :` (układ kolumn [?]) [G 132]; szkielet z `CZYTAJ WIERSZ : A` i `GDY A (I) = 48`, w którym zdania zastąpiono `...` [G 135].
- Programy `G-130-czytaj-abc` (**[?]** `DRUKUJ  3,3  : A,B,C` bez nawiasów w druku) i `G-136-czytaj-oktalnie` są w `programy/`.
