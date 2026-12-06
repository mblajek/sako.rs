# SB-059-blok-dwuwym-powtorz-J

źródło: SB [59]
wynik: brak

trzy pętle `*)`…`POWTORZ : J=0(1)3` po wierszach bloku (2,3)

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CALKOWITE : J
BLOK(2,3): A
CZYTAJ : *A
S=0
*) S=S+A(0,J)
POWTORZ : J=0(1)3
*) S=S+A(1,J)
POWTORZ : J=0(1)3
*) S=S+A(2,J)
POWTORZ : J=0(1)3
DRUKUJ(4.6): S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
-2.  3.5  20.  131.1  -0.051  10.2
8.777  1.  155.  56000.  -99.9  -40.44
*
```

## Uwagi
**Rozbieżność druku**: w danych `56000.` zamiast `5600.` — zachowane jak w druku. Rysunek nawiasów pominięty
