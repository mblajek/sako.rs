# JL-110-przyklad02

źródło: JL 110 / 111
wynik: maszynowy
porównanie: spacje-luźne

pętla czytająca `gdy k]n:11,inaczej 17`, `calkowite`, blok `z(k)`, `strona`, `tekst wierszy 1`, `drukuj(5.3)` w `powtorz od`, etykieta `111a`, `stop 111a`, `chowaj slowniki`, `post mortem:60`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 2.
chowaj slowniki
post mortem:60
translacja
rozdzial:0
calkowite:n,k
blok(0):n,a,b,c
blok(999):z
111a)k=0
czytaj:n
n=n-1
17)czytaj:a,b,c
z(k)=a◊b/c
k=k+1
gdy k]n:11,inaczej 17
11)strona
tekst wierszy 1:
w a r t o s c i   z b i o r u   z
linia 3
*1)drukuj(5.3):z(k)
linia
powtorz od 1:k=0(1)n
stop 111a
koniec:0
```

## Dane
```
3
4.1
5
3.1
1.2
5.02
3.5
1
2.5
3
```

## Wynik
```
------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/60
SUPERVISOR = SVC    PAO = 15872    BEB = 42384
|
PRZYKLAD NR 2
|
|
|
|
|
 W A R T O S C I   Z B I O R U   Z
|
              +6.613
              +1.721
              +0.833
|
|
|
|
 ========
     PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 111A W ROZDZIALE 0 LR= 1273[?].
     POZOSTALO CZASU: 8000000.
 ========
|
   SLOWNIK ETYKIET.
|
   111A  1205     17  1213     11  1235      1  1251
|
      POST MORTEM.
|
      N 15871                 2
      B 15867  +2.500                      A 15869  +1.000
                                           C 15865  +3.000
      Z 13865  +6.613  +1.721  +0.833  +0.000
               +0.000  +0.000  +0.000  +0.000  +0.000  +0.000
               +0.000  +0.000  +0.000  +0.000  +0.000
      K 13864                 2
 ========
```

## Uwagi
Odstępy w wydruku odczytane ze skośnego skanu są przybliżone; wartości `+6.613 +1.721 +0.833` zgodne z `4.1·5/3.1`, `1.2·5.02/3.5`, `1·2.5/3`. `LR= 1273[?]`. Zmienna `n` zadeklarowana dwa razy (`calkowite`, `blok(0)`). W post mortem `N 15871 2` (po `n=n-1`). Czasy `POZOSTALO CZASU: 8000000.` (inne niż w pozostałych).
