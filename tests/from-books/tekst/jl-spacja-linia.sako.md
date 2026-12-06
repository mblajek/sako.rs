# JL-spacja-linia

źródło: JL 97–99
wynik: w tekście
porównanie: spacje-luźne

`SPACJA` i `LINIA` w JL.

## Kod 1
```
CALKOWITE : W,H
W = -28
H = -32
DRUKUJ (2) : W                /W = - 28/
SPACJA (3)
DRUKUJ (3) : H                /H = - 32/
```

Pola: `(2)` = 2 cyfry + znak, `(3)` = 3 cyfry + znak; wg reguły ze `DRUKUJ (I)`: `-28`, 3 spacje, ` -32`. Deklaracja i przypisania dodane według komentarzy w źródle (`W = -28`, `H = -32`).

## Wynik 1
```
-28    -32
```

## Kod 2
```
LINIA 10
```

Drukowanie rozpoczęłoby się od 11-go wiersza [JL 99].

## Kod 3
```
LINIA 0
```

Jedynie powrót karetki do początku wiersza [JL 99].

## Kod 4
```
STRONA
```

Strona ma 66 wierszy [JL 99].

## Uwagi
- Przypadek 1: rysunek `- 28`, trzy spacje (klamra „3 spacje”), `- 32` nie rozstrzyga, czy znak `-` stoi tuż przed cyfrą [niepewność]. W druku zapis `SPACJA (3)` w nawiasie, w składni `SPACJA n` [JL 97–98].
- Pominięto przykład `DRUKUJ (5.3) : ZW1`, `LINIA`, `DRUKUJ (2.3) : ZAP` [JL 99]: wartości `ZW1` i `ZAP` nie są podane.
