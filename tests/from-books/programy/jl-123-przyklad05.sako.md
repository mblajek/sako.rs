# JL-123-przyklad05

źródło: JL 123 / 124
wynik: maszynowy
porównanie: spacje-luźne

pętle `powtorz od 5`, `a(k)=a(k)◊lz`, `czytaj:lz,*a`, `drukuj(10.3)` w pętli, `linia`, `stop 7`, post mortem:55

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 5.
chowaj slowniki
post mortem:55
translacja
rozdzial:7
calkowite:n,k
blok(99):a
7)czytaj:n
n=n-1
struktura(n):a
czytaj:lz,*a
*5)a(k)=a(k)◊lz
powtorz od 5:k=0(1)n
linia 5
*5a)drukuj(10.3):a(k)
linia
powtorz od 5a:k=0(1)n
stop 7
koniec:7
```

## Dane
```
6
5.5
1.5 3 5.1 8.3 9.2 7.1
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(C) - 5.5.72(126)/24
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 5
|
|
|
|
|
|
|
|
        +8.250
       +16.500
       +28.050
       +45.650
       +50.600
       +39.050
|
|
|
|
|
|
|
|
========
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 7 W ROZDZIALE 7 LR= 1264.
    POZOSTALO CZASU: 7999999.
|
========
|
    SLOWNIK ETYKIET.
|
    7 1205     5 1220     5A 1242
|
    POST MORTEM.
|
    A 15672 +8.250     +1.650E+1 +2.805E+1 +4.565E+1
            +5.060E+1  +3.905E+1 +0.000    +0.000    +0.000
            +0.000     +0.000    +0.000    +0.000    +0.000
            +0.000
    N 15671          5     LZ 15668 +5.500
    K 15667          5
========
```

## Uwagi
Wydruk „przybliżony” (skos). `+8.250 … +39.050`. W post mortem elementy bloku w postaci `+1.650E+1`, a zera `+0.000`; `N 15671 5`, `K 15667 5` (zmienna pętli kończy z wartością graniczną). W komentarzu `LZ` zapisano jako „IZ” (literówka podręcznika). Etykieta `5A`.
