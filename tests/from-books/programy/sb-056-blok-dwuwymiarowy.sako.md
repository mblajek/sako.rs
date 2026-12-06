# SB-056-blok-dwuwymiarowy

źródło: SB [56–57]
wynik: brak

`BLOK (2,3) : A`, 12 zapisów `S=S+A(i,j)`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

BLOK (2,3) : A
CZYTAJ : *A
S=0
S=S+A(0,0)
S=S+A(0,1)
S=S+A(0,2)
S=S+A(0,3)

S=S+A(1,0)
S=S+A(1,1)
S=S+A(1,2)
S=S+A(1,3)

S=S+A(2,0)
S=S+A(2,1)
S=S+A(2,2)
S=S+A(2,3)
DRUKUJ (4.6) : S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
-2.
3.5
20.
131.1
-0.051
10.2
8.777
1.
155.
5600.
-99.9
-40.44
*
```

## Uwagi
W tekście `BLOK (2.3)` z kropką; w kodzie przecinek. Różnica `5600.` (PDF 56–57, 60) vs `56000.` (PDF 59) → patrz SB-059
