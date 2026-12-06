# SB-054-suma-bloku-powtorz

źródło: SB [54–55]
wynik: brak

`CALKOWITE : I`, `POWTORZ : I=0(1)9`, `A(I)`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CALKOWITE : I
BLOK (9) : A
CZYTAJ : *A
S=0
*) S=S+A(I)
POWTORZ : I=0(1)9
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
Te same dane co SB-051, więc można porównać wynik z SB-051; `CALKOWITE : I` w tekście objaśniono jako `(I)`
