# SB-051-suma-bloku

źródło: SB [51–52]
wynik: brak

`BLOK(9) : A`, `CZYTAJ: *A`, indeksy stałe, dane bloku zakończone `*`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

BLOK(9) : A
CZYTAJ: *A
S=0
S=S+A(0)
S=S+A(1)
S=S+A(2)
S=S+A(3)
S=S+A(4)
S=S+A(5)
S=S+A(6)
S=S+A(7)
S=S+A(8)
S=S+A(9)
DRUKUJ (4.6) : S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
1.
-2.
5.
100.
200.
55.5
0.
0.1
0.02
7.
*
```

## Uwagi
Dane: 10 liczb w kolumnie + `*`; alternatywny układ (kilka liczb w wierszu) w [SB 53] — testy z SB w katalogach tematycznych (`tests/from-books/*/sb-*.sako.md`) nie zawiera, układ wspomniany w tekście. Wynik sumy w źródle nie podany
