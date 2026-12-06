# NWD i NWW: podprogram z wynikiem całkowitym

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Formuła operacyjna `(G)=NWD(X,Y)`, `CALKOWITE` w programie głównym i w podprogramie, `DIV` i `MOD`, układ: główny, `STOP`, `PODPROGRAM`, `KONIEC`.

## Kod
```
K) NWD i NWW kilku par, podprogram NWD
CALKOWITE : M,X,Y,G,W,K
CZYTAJ : M
TEKST :
  X    Y   NWD   NWW
LINIA
*) CZYTAJ : X
CZYTAJ : Y
(G)=NWD(X,Y)
W=DIV(X,G)◊Y
DRUKUJ (4) : X
DRUKUJ (4) : Y
DRUKUJ (5) : G
DRUKUJ (6) : W
LINIA
POWTORZ : K=1(1)M
STOP NASTEPNY
PODPROGRAM : (G)=NWD(A,B)
CALKOWITE : G,A,B,T
1) GDY B = 0 : 2, INACZEJ 3
2) G=A
WROC
3) T=MOD(A,B)
A=B
B=T
SKOCZ DO 1
KONIEC
```

## Dane
```
3
12
18
7
13
100
75
```

## Wynik
```
X    Y   NWD   NWW
   12   18     6     36
    7   13     1     91
  100   75    25    300
|
```
