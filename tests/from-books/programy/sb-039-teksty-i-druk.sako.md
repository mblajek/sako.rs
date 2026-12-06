# SB-039-teksty-i-druk

źródło: SB [39–42]
wynik: w tekście

`CALKOWITE`, `CZYTAJ` całkowite i ułamkowe, `LINIA`, `TEKST :`, `SPACJA`, `DRUKUJ (3)`, `DRUKUJ (3.3)`, `DRUKUJ (2.5)`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

TRANSLACJA

CALKOWITE : N,M
CZYTAJ : N,M,A,DELTA
LINIA 1
TEKST :
DRUKOWANIE WYNIKOW
LINIA 2
TEKST :
N =
DRUKUJ (3) : N
SPACJA 2
TEKST :
M =
DRUKUJ (3) : M
LINIA 1
TEKST :
A =
DRUKUJ (3.3) : A
LINIA 1
TEKST :
DELTA =
DRUKUJ (2.5) : DELTA
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
127
-5
6.
0.321
```

## Wynik
```
DRUKOWANIE WYNIKOW
|
N=+127 M=  -5
|
A= +6.000
|
DELTA= +0.32100
```

## Uwagi
Czołówka **bez** `NIWELUJ NADMIARY`. Wydruk końcowy ([SB 42]) i pośrednie wiersze w tekście różnią się liczbą spacji (`N=+127 M=  -5` vs `N = +127`, `A= +6.000`) [?]; w `.wynik` wersja końcowa. Puste wiersze w wydruku zgodne z `LINIA 2`/`LINIA 1`
