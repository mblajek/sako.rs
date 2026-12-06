# SB-049-powtorzenia-rozwiniete

źródło: SB [49]
wynik: brak

zadanie `y=PWK(1-X◊X)` dla x=0.2,0.4,0.6,0.8 bez `POWTORZ` (rozwinięte)

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

X=0.2
Y = PWK(1- X◊X)
DRUKUJ (5.5) : Y
X=0.4
Y = PWK (1 - X◊X)
DRUKUJ (5.5) : Y
X=0.6
Y = PWK (1 - X◊X)
DRUKUJ (5.5) : Y
X=0.8
Y = PWK (1 - X◊X)
DRUKUJ (5.5) : Y
STOP NASTEPNY
KONIEC:O
```

## Uwagi
Czołówka `WYJSCIE:O=PDW(DW,DDW1);` bez spacji przed `;`. `PWK(1- X◊X)` ze spacją tylko po `-` (jak w druku). Wartości w tekście nie podane
