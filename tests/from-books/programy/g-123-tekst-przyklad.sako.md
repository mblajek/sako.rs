# G-123-tekst-przyklad

źródło: G [123–124]
wynik: w tekście

`TEKST` (pomijanie spacji wiodących/końcowych w wierszu, wewnętrzne wypisywane), sklejanie dwóch `TEKST`

## Kod
```
LINIA
DRUKUJ (1) : 123
TEKST
  TO  JEST  TE
TEKST
  KST
DRUKUJ (1) : 1234
STOP NASTEPNY
KONIEC
```

## Wynik
```

123TO  JEST  TEKST 1234
```

## Uwagi
**[?]** wg reguły o znaku liczby przed `123` powinna być spacja (` 123TO…`); druk jej nie ma. Wiersze `  TO  JEST  TE` z 2 spacjami wiodącymi (nieistotnymi)
