# JL-139-przyklad09

źródło: JL 139 / 140
wynik: maszynowy
porównanie: spacje-luźne

wyrażenie z funkcjami `pwk`, `abs`, `exp`, `ln`, `pws`, `mod`; **`czytaj wiersz:tyt`/`drukuj wiersz:tyt`** (`calkowite:*tyt`, `blok(119):tyt`); `gdy mod(k,3)=0:nastepny,inaczej 3b`; `linia`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 9.
chowaj slowniki
post mortem:60
translacja
rozdzial:0
calkowite:k,n,*tyt
blok(0):n,a1,a2,a3,a4,a5
blok(999):z
blok(119):tyt
1st)czytaj:n
n=n-1
*5)czytaj:a1,a2,a3,a4,a5
z(k)=pwk(abs(exp(a5◊ln(a1))/a3)◊a4)
z(k)=z(k)◊exp(a3◊ln(a1◊a2/a4))
z(k)=pws(z(k))
powtorz od 5:k=0(1)n
strona
linia 5
czytaj wiersz:tyt
drukuj wiersz:tyt
linia 2
*1)gdy mod(k,3)=0:nastepny,inaczej 3b
linia
3b)drukuj(7.5):z(k)
powtorz od 1:k=0(1)n
stop 1st
koniec:0
```

## Dane
```
4
10
11.1
12
15.5
20
2.5
3.1
15.8
1
2.5
7
8.4
10
12
3.1
7.3
5.2
2.4
1.5
4
z b i o r   w a r t o s c i   z
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/65
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 9
|
|
|
|
|
|
Z B I O R   W A R T O S C I   Z
|
|
+5913215.11047[?]   +44636.25901      +562.96898
     +46.14414[?]
|
|
|
|
|
========
    PRZYCZYNA ZAKOŃCZENIA PROGRAMU SAKO  STOP 1ST W ROZDZIALE 0 LR= 1308[?].
    POZOSTALO CZASU: 7999999.
|
========
|
    SLOWNIK ETYKIET.
|
    1ST 1205     5 1211     1 1278     3B 1290
|
    POST MORTEM.
|
  N 15871         3    A1 15869 +7.300
 A2 15867 +5.200       A3 15865 +2.400
 A4 15863 +1.500       A5 15861 +4.000
  Z 13861 +5.915E+6[?] +4.464E+4  +5.630E+2[?]  +4.614E+1
          +0.000    +0.000     +0.000     +0.000    +0.000     +0.000
          +0.000    +0.000     +0.000     +0.000    +0.000
TYT 13741          46           1         22           1
                   29           1         55           1          38
                    1           1         43           1          21
  K 13740         3
========
```

## Uwagi
Cztery wartości `+5913215.11047[?]  +44636.25901  +562.96898  +46.14414[?]` (dwie z niepewnym odczytem `[?]`; post mortem: `+5.915E+6[?]`, `+4.464E+4`, `+5.630E+2[?]`, `+4.614E+1`). Wartość pierwszego wyrazu zapisana różnie: `+5913215.11047[?]` w wydruku, `+5.915E+6[?]` w post mortem (zaokrąglenie dałoby 5.913E+6; jedna z dwóch cyfr to nieczytelność). Zdanie `gdy mod(k,3)=0:nastepny,inaczej 3b` pomija `linia` co trzeci element (stąd trzy liczby w pierwszym wierszu i jedna w drugim). Ostatni wiersz danych: rozstrzelony tekst (odstępy między wyrazami po kilka spacji; dokładna liczba niepewna). `post mortem` pokazuje wiersz `TYT` jako kody znaków. `LR= 1308[?]`.
