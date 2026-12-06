# SB-029-obwod-trojkata

źródło: SB [29–30]
wynik: brak

podprogram wielu zmiennych `DLUGOSC (X,Y,U,V)`, wywołania w programie głównym

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

X=0
Y=1
U=3
V=2
P=5
Q=-1
A=DLUGOSC(X,Y,U,V)
B=DLUGOSC(U,V,P,Q)
C=DLUGOSC(P,Q,X,Y)
S=A+B+C
DRUKUJ (3.7) :S
STOP NASTEPNY

PODPROGRAM : DLUGOSC (X,Y,U,V)
DLUGOSC () = PWK ((X-U)*2 + (Y-V)* 2
WROC
KONIEC:O
```

## Uwagi
Nawias zamykający po `(Y-V)* 2` brak w druku (nawias `((` podwójny po `PWK`) — literówka zachowana. Osobna literówka na PDF 29 `(Y-X)` jest tylko we fragmencie
