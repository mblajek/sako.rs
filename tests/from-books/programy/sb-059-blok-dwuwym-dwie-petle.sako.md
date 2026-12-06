# SB-059-blok-dwuwym-dwie-petle

źródło: SB [59–60]
wynik: brak

pętle zagnieżdżone: `* *) S=S+A(I,J)` / `POWTORZ : J=0(1)3` / `POWTORZ : I=0(1)2`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

CALKOWITE : I,J
BLOK (2,3) : A
CZYTAJ : *A
S=0
* *) S=S+A(I,J)
POWTORZ : J=0(1)3
POWTORZ : I=0(1)2
DRUKUJ (4.6) : S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE
-2.  3.5  20.  131.1  -0.051  10.2
8.777  1.  155.  5600.  -99.9  -40.44
*
```

## Uwagi
Etykieta `* *)` w druku (odpowiednik `**)` z opisu, spacja między gwiazdkami); w uwadze `**)`
