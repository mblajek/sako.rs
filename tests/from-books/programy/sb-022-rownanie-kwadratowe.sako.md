# SB-022-rownanie-kwadratowe

źródło: SB [22]
wynik: brak

`PWK`, nazwy wieloznakowe (`DELTA`, `X1`), `DRUKUJ (2.3) : X1, X2`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

A = 1
B = -3
C = 2
DELTA = B*2 - 4◊A◊C
X1 = (-B - PWK(DELTA)) / (2◊A)
X2 = (-B + PWK(DELTA)) / (2◊A)
DRUKUJ (2.3) : X1, X2
STOP NASTEPNY
KONIEC:O
```

## Uwagi
Dane A=1,B=-3,C=2 w programie; pierwiastki (1 i 2) w tekście nie wydrukowane
