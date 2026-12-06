# SB-066-iloczyn-skalarny

źródło: SB [66–67]
wynik: brak

podprogram z blokami `*U,*V`, `STRUKTURA (2) : U,V`, `ILOCZYN ( ) = S`, wywołania na blokach

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA
BLOK (2) : A,B
CZYTAJ: *A, *B
P = ILOCZYN(*A, *B)
Q = ILOCZYN(*A, *A)
R = ILOCZYN(*B, *B)
C = P/PWK (Q◊R)
DRUKUJ (4.6) : C
STOP NASTEPNY
PODPROGRAM : ILOCZYN(*U, *V)
CALKOWITE : I
STRUKTURA (2) : U,V
S=0
 *) S=S+U(I)◊V(I)
POWTORZ : I=0(1)2
ILOCZYN ( ) = S
WROC
KONIEC
```

## Dane
```
DANE:
-1.   2.5   -0.76
*
10.   8.1   -3.01
*
```

## Uwagi
`KONIEC` **bez** `:O`. Spacje przed `*)` wiodące (jak w druku). Cosinus nie podany
