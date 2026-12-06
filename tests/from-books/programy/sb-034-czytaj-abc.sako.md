# SB-034-czytaj-abc

źródło: SB [34–35]
wynik: brak

`CZYTAJ : A, B, C`, arkusz danych z komentarzami, `DRUKUJ (2.3)`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CZYTAJ : A, B, C

DELTA = B◊B - 4◊A◊C

X1 = (-B - PWK (DELTA)) /(2◊A)

X2 = (-B + PWK (DELTA)) /(2◊A)
DRUKUJ (2.3) : X1, X2
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE
A=1.
B=-3.
C=2.
```

## Uwagi
Wersja arkusza „DANE / A = 1. …” i warianty (bez komentarzy, przestawiona kolejność, liczby całkowite) w testy z SB w katalogach tematycznych (`tests/from-books/*/sb-*.sako.md`)
