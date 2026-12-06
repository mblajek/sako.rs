# Tabela pierwiastków i sinusów

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Pętla po liczbach ułamkowych `X=0.(0.1)1.`, funkcje `PWK` i `SIN`, `TEKST`, `SPACJA`, `DRUKUJ (1,3)`.

## Kod
```
K) tabela x, PWK(x), SIN(x)
TEKST :
     X     PWK(X)    SIN(X)
LINIA
*) DRUKUJ (1,3) : X
SPACJA 3
DRUKUJ (1,5) : PWK(X)
SPACJA 3
DRUKUJ (1,5) : SIN(X)
LINIA
POWTORZ : X=0.(0.1)1.
STOP NASTEPNY
KONIEC
```

## Wynik
```
X     PWK(X)    SIN(X)
+0.000   +0.00000   +0.00000
+0.100   +0.31623   +0.09983
+0.200   +0.44721   +0.19867
+0.300   +0.54772   +0.29552
+0.400   +0.63246   +0.38942
+0.500   +0.70711   +0.47943
+0.600   +0.77460   +0.56464
+0.700   +0.83666   +0.64422
+0.800   +0.89443   +0.71736
+0.900   +0.94868   +0.78333
+1.000   +1.00000   +0.84147
|
```
