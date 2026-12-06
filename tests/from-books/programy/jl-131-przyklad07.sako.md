# JL-131-przyklad07

źródło: JL 131 / 132
wynik: maszynowy
porównanie: spacje-luźne

blok dwuwymiarowy `blok(49,49)`, `struktura(ilw,ilk):a`, **pętla podwójna** `**1)`, `rob=c(i,j)`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 7.
chowaj slowniki
post mortem:60
nazwa:przyk7
translacja
rozdzial:0
calkowite:i,j,ilw,ilk
blok(49,49):a,c
blok(49):b
1ab)czytaj:ilw,ilk
ilw=ilw-1
ilk=ilk-1
struktura(ilw,ilk):a
struktura(ilw):b
czytaj:*a,*b
**1)c(i,j)=a(i,j)◊b(i)
powtorz od 1:i=0(1)ilw
powtorz od 1:j=0(1)ilk
strona
linia 3
**2)rob=c(i,j)
drukuj(10.3):rob
linia
powtorz od 2:i=0(1)ilw
linia 2
powtorz od 2:j=0(1)ilk
stop 1ab
koniec:0
```

## Dane
```
3
4
10 15.2 3.12 21.27
1.5 4.3 1 51.3
2.3 1.3 7.1 153.2
*
5 3 7.1
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/64
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 7
|
         +50.000
          +4.500
         +16.330
|
|
         +76.000
         +12.900
          +9.230
|
|
         +15.600
          +3.000
         +50.410
|
|
        +106.350
        +153.900
       +1087.720
|
|
|
|
|
|
|
========
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 1AB W ROZDZIALE 0 LR= 1322.
    POZOSTALO CZASU: 7999999.
|
========
|
    SLOWNIK ETYKIET.
|
    1AB 1205     1 1247     2 1284
|
    POST MORTEM.
|
  A 10872 +1.000E+1 +1.520E+1  +3.120    +2.127E+1
          +1.500    +4.300     +1.000    +5.130E+1 +2.300   +1.300
          +7.100    +1.532E+2  +0.000    +0.000    +0.000
  C  5872 +5.000E+1 +7.600E+1  +1.560E+1 +1.064E+2
          +0.000    +0.000     +0.000    +0.000    +0.000   +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000
  B  5772 +5.000    +3.000     +7.100    +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000   +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000
ILW  5771         2   ILK   5770        3
  J  5765         3     I   5764        2
ROB  5760 +1.088E+3
========
```

## Uwagi
Wydruk „skośny i zakrzywiony”, układ kolumn niepewny. Wartości z druku w kolejności wierszy 4 trójek (kolumny macierzy C). Uwaga: `+106.350 / +153.900 / +1087.720` to trzy wyrazy czwartej kolumny; w post mortem `C` ma `+1.064E+2` (zaokrąglone). `ROB 5760 +1.088E+3`. W komentarzu graficznym pojawia się „A(0,0)…” itp. Etykiety `1AB`, `1`, `2`.
