# G-121-linia-przyklad2

źródło: G [121]
wynik: w tekście

`LINIA`, `DRUKUJ (1)`, `DRUKUJ (2)`

## Kod
```
LINIA
DRUKUJ (1) : 1234
LINIA
DRUKUJ (1) : 12345
DRUKUJ (2) : 1
STOP NASTEPNY
KONIEC
```

## Wynik
```

 1234
 12345  1
```

## Uwagi
Źródło pokazuje układ „␣1234 / ␣12345␣␣1”; pierwsze `LINIA` daje dodatkowy NL na początku (nie pokazany w druku; w Wyniku jest to jawny pusty pierwszy wiersz)
