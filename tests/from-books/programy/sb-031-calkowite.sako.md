# SB-031-calkowite

źródło: SB [31–32]
wynik: brak

`CALKOWITE : A, B, C` przed użyciem, `DELTA=B◊B-4◊A◊C`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA
CALKOWITE : A, B, C

A=1

B=-3

C=2

DELTA=B◊B-4◊A◊C

X1= (-B-PWK(DELTA)) /(2◊A)

X2= (-B+PWK(DELTA)) /(2◊A)

DRUKUJ(2.3) :X1, X2

STOP NASTEPNY

KONIEC:O
```

## Uwagi
Pusty wiersz między każdym zdaniem — jak w druku. Błędny wariant (CALKOWITE po przypisaniach) — testy z SB w katalogach tematycznych (`tests/from-books/*/sb-*.sako.md`)
