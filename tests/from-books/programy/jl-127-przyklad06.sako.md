# JL-127-przyklad06

źródło: JL 127 / 128
wynik: maszynowy
porównanie: spacje-luźne

`opisz program`, `nazwa:przyk6`, dwa bloki wejściowe `*a,*b`, `strona`, dwie kolumny `drukuj(10.3):c(k),d(k)`

## Kod
```
p:sako,program;
wy:0=pdw(dx,ddx1);
t:przyklad nr 6.
opisz program
nazwa:przyk6
translacja
rozdzial:0
calkowite:n,k
blok(999):a,b,c,d
11)czytaj:n
n=n-1
struktura(n):a,b
czytaj:*a,*b
strona
linia 3
*1)c(k)=a(k)+b(k)
d(k)=a(k)◊b(k)
drukuj(10.3):c(k),d(k)
linia
powtorz od 1:k=0(1)n
stop 11
koniec:0
```

## Dane
```
4
1.7 21.3 71.5 31.5
*
2.5 3.1 100.1 7.37
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/63
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 6
|
|
|
|
|
|
|
|
OPIS   ROZDZIALU:      0
|
DLUGOŚĆ ROZDZIALU=    885
DLUGOŚĆ POLA ZMIENNYCH=   8005
POLE WOLNE ZACZYNA SIE   OD 2090
POLE ZMIENNYCH ZACZYNA SIE   OD 7867
POLE WOLNE=      5777
|
|
|
|
    PROGRAM SAKO
|
NAZWA   PRZYK6
LICZBA ROZDZIAŁOW    1
NA BĘBNIE
WOLNY BĘBEN41096
DLUGOŚĆ PROGRAMU  885
DLUGOŚĆ SEKCJI START  403
MAX ADRES PAO15872
WYMAGANY BEBEN    0
|
|
|
|
|
|
|
|
|
|
|
|
            +4.200            +4.250
           +24.400           +66.030
          +171.600         +7157.150
           +38.870          +232.155
```

## Uwagi
Wydruk z polskimi znakami w opisie (`DLUGOŚĆ`, `BĘBNIE`, `ROZDZIAŁOW`) tak jak w druku; reszta bez ogonków. Wartości: kolumna `c`: `+4.200 +24.400 +171.600 +38.870`, kolumna `d`: `+4.250 +66.030 +7157.150 +232.155`. Wydruk bez „PRZYCZYNY” (brak `zako`). Kolumny w przybliżeniu.
