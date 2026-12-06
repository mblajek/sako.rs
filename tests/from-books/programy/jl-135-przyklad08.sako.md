# JL-135-przyklad08

źródło: JL 135 / 136–137
wynik: maszynowy
porównanie: spacje-luźne

jak 7, ale macierz `blok(40,40):a,b,c`, `rozdzial:333`, etykiety `33`, `7a`, `drukuj(7.5)`, `opisz program`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 8.
opisz program
chowaj slowniki
post mortem:60
nazwa:przyk8
translacja
rozdzial:333
calkowite:ilw,ilk,i,j
blok(40,40):a,b,c
blok(0):ilw,ilk
7a)czytaj:ilw,ilk
ilw=ilw-1
ilk=ilk-1
struktura(ilw,ilk):a,b
czytaj:*a,*b
**2)c(i,j)=a(i,j)◊b(i,j)
powtorz od 2:i=0(1)ilw
powtorz od 2:j=0(1)ilk
linia
**33)rob=c(i,j)
drukuj(7.5):rob
linia
powtorz od 33:i=0(1)ilw
linia 2
powtorz od 33:j=0(1)ilk
stop 7a
koniec:333
```

## Dane
```
3
2
1.1 10.1
3 2.1
10.75 3.1
*
2.1 4.7
101.33 1.2
2.1 3.5
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(C) - 4.5.72(125)/29
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 8
|
OPIS   ROZDZIALU:      333
DLUGOSC ROZDZIALU=    932
DLUGOSC POLA ZMIENNYCH= 10098
POLE WOLNE ZACZYNA SIE   OD 2137
POLE ZMIENNYCH ZACZYNA SIE   OD 5774
POLE WOLNE=      3637
|
|
|
|
    PROGRAM SAKO
|
NAZWA   PRZYK8
LICZBA ROZDZIALOW    2
NA BEBNIE
WOLNY BEBEN40977
DLUGOSC PROGRAMU 1004
DLUGOSC SEKCJI START  403
MAX ADRES PAO15872
WYMAGANY BEBEN    0
|
         +2.31000
       +303.99000
        +22.57500
|
|
        +47.47000
         +2.52000
        +10.85000
|
|
|
|
========
    PRZYCZYNA ZAKOŃCZENIA PROGRAMU SAKO  STOP ZA W ROZDZIALE 333 LR= 1323.
    POZOSTALO CZASU: 7999999.
|
========
|
    SLOWNIK ETYKIET.
|
    7A 1205     2 1247     33 1285
|
    POST MORTEM.
|
  A 12510 +1.100    +1.010E+1  +3.000    +2.100
          +1.075E+1 +3.100     +0.000    +0.000    +0.000     +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000
  B  9148 +2.100    +4.700     +1.013E+2 +1.200
          +2.100    +3.500     +0.000    +0.000    +0.000     +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000
  C  5786 +2.310    +4.747E+1  +0.000    +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000     +0.000
          +0.000    +0.000     +0.000    +0.000    +0.000
ILW  5785         2   ILK   5784        1
  J  5779         1     I   5778        2
ROB  5774 +1.085E+1
========
```

## Uwagi
**Rozbieżność:** program ma `stop 7a`, a wydruk `STOP ZA W ROZDZIALE 333` (odczyt `7A` jako `ZA` lub błąd druku). Program deklaruje `blok(0):ilw,ilk` po `calkowite:ilw,ilk` (podwójnie). Wyniki w kolumnach `+2.31000 +303.99000 +22.57500` i `+47.47000 +2.52000 +10.85000`. Wydruk zaczyna się w dolnej części PDF 136 i trwa na 137. Nagłówek `BCP(A) 233/573`.
