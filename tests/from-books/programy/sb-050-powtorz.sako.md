# SB-050-powtorz

źródło: SB [50]
wynik: brak

`*)` + `POWTORZ: X = 0.2 (0.2) 0.8` (pętla na zmiennej ułamkowej)

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

*)Y = PWK(1 - X◊X)
DRUKUJ (5.5):Y
POWTORZ: X = 0.2 (0.2) 0.8
STOP NASTEPNY
KONIEC:O
```

## Uwagi
Odpowiada programowi SB-049; można je skonfrontować (te same wartości)
