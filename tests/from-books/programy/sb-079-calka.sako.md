# SB-079-calka

źródło: SB [78–79]
wynik: brak

funkcja jako argument podprogramu `F()`, `PODSTAW:H(.,K)`, całka metodą 9 punktów

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CZYTAJ:K
I1=CALKA(0.0,1.0,G())
PODSTAW:H(.,K)
I2=CALKA(0.5,1.0,H())
LINIA 1
DRUKUJ(3.5):I1,I2
STOP NASTEPNY

PODPROGRAM:CALKA(A;B,F())[?]
DX=(B-A)/8
S=0
*)S=S+F(X)
POWTORZ:X=A(DX)B
CALKA()=(B-A)◊S/9
WROC

PODPROGRAM:G(X)
G()=PWK(1-X*3)
WROC
PODPROGRAM:H(X, K)
H()=PWK(1-K◊SIN(X)*2)
WROC
KONIEC:O
```

## Dane
```
0.5
```

## Uwagi
`PODPROGRAM:CALKA(A;B,F())[?]` — średnik w nagłówku (PDF 79), na PDF 78 ten sam nagłówek z przecinkiem; druk zachowany. Wartości I1, I2 w źródle nie podane. Dane `0.5` zaraz po `KONIEC:O` bez nagłówka
