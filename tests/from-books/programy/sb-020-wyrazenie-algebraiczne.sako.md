# SB-020-wyrazenie-algebraiczne

źródło: SB [19–20]
wynik: brak

kolejność przypisań, zmienne `U,V,Y,X,Z`, potęga `*2`, `DRUKUJ (2.8) : Z`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

U = 0.3
V = -4
Y = 2.7
X = 5◊U*2 - V
Z = (X*2 + Y*2) / 2 - 3◊(X - Y)*2
DRUKUJ (2.8) : Z
STOP NASTEPNY
KONIEC:O
```

## Uwagi
Linia `Z =` wyblakła w druku [?]: odczyt `(X*2 + Y*2) / 2 - 3◊(X - Y)*2`. Program sklejony z dwóch bloków (PDF 20)
