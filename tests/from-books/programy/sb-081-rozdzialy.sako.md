# SB-081-rozdzialy

źródło: SB [81–82]
wynik: brak

`ROZDZIAL : 1/2`, `IDZ DO ROZDZIALU`, `BLOK(0) : A,B,C` identyczne w obu rozdziałach, `KONIEC:1`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

ROZDZIAL : 1
BLOK(0) : A,B,C
CZYTAJ : *A, *B, *C
IDZ DO ROZDZIALU : 2

ROZDZIAL : 2
BLOK(0) : A,B,C
DELTA = B◊B - 4◊A◊C
X1 = (-B - PWK(DELTA))/(2◊A)
X2 = (-B + PWK(DELTA))/(2◊A)
DRUKUJ (2.3) : X1, X2
STOP NASTEPNY
KONIEC:1
```

## Dane
```
DANE :
1.
*
-3.
*
2.
*
```

## Uwagi
Dane jak w SB-034 (A=1, B=-3, C=2); wyniki nie wydrukowane
