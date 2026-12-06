# G-spacja-linia-strona

źródło: G 118–122
wynik: w tekście
porównanie: ścisłe

`SPACJA`, `LINIA`, `STRONA`. Źródło opisuje znaczenie zdań, ale nie podaje wydruków, więc przypadki sprawdzają tłumaczenie. Przypadki 8–9 są błędne.

## Kod 1
```
SPACJA
```

Jedna spacja [G 118].

## Kod 2
```
SPACJI : 1
```

Jedna spacja [G 118].

## Kod 3
```
SPACJI 1
```

Jedna spacja [G 118].

## Kod 4
```
SPACJA : 0
```

Zdanie puste [G 118].

## Kod 5
```
LINIA
```

Równoważne `LINII : 1` [G 120].

## Kod 6
```
LINIA 0
```

Wypisuje tylko CR (bez NL): nakładanie tekstów [G 120].

## Kod 7
```
STRONA
```

Znak nowej strony; na drukarce wierszowej następna strona [G 122].

## Kod 8
```
SPACJA A
```

## Błąd 8
```
A ułamkowa
```

## Kod 9
```
LINIA : A1
```

## Błąd 9
```
A1 ułamkowa
```

## Uwagi
Pominięto zdania wymagające kontekstu, którego źródło nie podaje: `SPACJI -I` (I=4: bezwzględna wartość, 4 spacje) i `LINII I-4` (I musi być określone) [G 118, 120]; programy z wydrukiem są w `programy/g-118-spacja-przyklad2` i `programy/g-121-linia-przyklad2`.
