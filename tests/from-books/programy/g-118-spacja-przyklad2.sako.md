# G-118-spacja-przyklad2

źródło: G [118–119]
wynik: w tekście

`CALKOWITE`, `SPACJI I+2`, `SPACJI -I` (wartość bezwzględna), `DRUKUJ (1)`

## Kod
```
CALKOWITE : I
I = 4
DRUKUJ (1) : 123
SPACJI I+2
DRUKUJ (1) : 4567
   SPACJI -I
STOP NASTEPNY
KONIEC
```

## Wynik
```
 123      | 4567    |
```

## Uwagi
**[?]** Wydruk zawiera znak `\|`, którego program nie generuje — prawdopodobnie znacznik autora („granica” miejsc); `.wynik` zawiera go dosłownie. Pierwsza spacja = znak plus. W `.sako` wiodące 3 spacje przy `SPACJI -I` jak w druku
