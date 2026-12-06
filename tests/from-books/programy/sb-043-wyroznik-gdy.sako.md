# SB-043-wyroznik-gdy

źródło: SB [43–44]
wynik: brak

`GDY DELTA ] 0 : 1, INACZEJ 2`, etykiety `1)`,`2)`,`3)`, `TEKST :`, `DRUKUJ (5.5)`, `SPACJA 5`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CZYTAJ : A,B,C
DELTA = B◊B - 4◊A◊C
GDY DELTA ] 0 : 1, INACZEJ 2
1) X1 = (-B - PWK (DELTA)) /(2◊A)
X2 = (-B + PWK (DELTA)) /(2◊A)
LINIA 1
TEKST :
X1 =
DRUKUJ (5.5) : X1
SPACJA 5
TEKST :
X2 =
DRUKUJ (5.5) :X2
STOP NASTEPNY
2) GDY DELTA=0:1, INACZEJ 3
3) LINIA 1
TEKST :
WYROZNIK UJEMNY
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
A=1.
B=-3.
C=2.
```

## Uwagi
W tekście `DELTA >[?] 0`. Zdanie `2) GDY DELTA=0:1, INACZEJ 3` jest nadmiarowe logicznie (dochodzi się do niego tylko dla DELTA<0); w druku bez uwagi
