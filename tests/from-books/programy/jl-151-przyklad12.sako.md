# JL-151-przyklad12

źródło: JL 151 / 152 (komentarz 153)
wynik: maszynowy
porównanie: spacje-luźne

całkowanie metodą prostokątów (sumowanie pól), `k)` jako wiersze komentarza (etykieta `k)`), `gdy xr2]x2:10,inaczej 5`, `xr1*10-0.5◊xr1*3`, post mortem z wartościami `E`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 12.
chowaj slowniki
post mortem:62
nazwa:przy12
translacja
rozdzial:0
calkowite:k,ip
blok(0):x1,x2,ip,k,n,dx,y1,y2,ys
blok(0):pc,xr1,xr2,pcp,msp,ms,psc
1)czytaj:x2,x1,ip
k)obliczenie pola
2)dx=(x2-x1)/ip
pc=0
k=1
ms=0
3)xr1=x1
4)y1=xr1*10-0.5◊xr1*3
xr2=xr1+dx
5)y2=xr2*10-0.5◊xr2*3
6)ys=(y1+y2)/2
pcp=ys◊dx
msp=pcp◊(ys/2)
7)pc=pc+pcp
ms=ms+msp
k=k+1
y1=y2
8)xr2=k◊dx+xr1
gdy xr2]x2:10,inaczej 5
k)obliczanie srodka ciezkosci pola
10)psc=ms/pc
linia 3
tekst:
pole calkowite=
drukuj(10.5):pc
linia 2
tekst:
srodek ciezkosci=
drukuj(10.5):psc
stop 1
koniec:0
```

## Dane
```
5
1
100
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(C) - 5.5.72(126)/22
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 12
|
|
|
|
|
|
|
|
|
POLE CAŁKOWITE=    +4441446.32395
|
SRODEK CIEZKOSCI=   +2557365.58507
|
|
|
|
|
================================================================
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 1 W ROZDZIALE 0 LR= 1329.
    POZOSTAŁO CZASU: 7999998.
|
================================================================
|
    SŁOWNIK ETYKIET.
|
    1  1205      2  1214      3  1229      4  1231      5  1246
    6  1258      7  1269      8  1280     10  1290
|
    POST MORTEM.
|
    X1 15870 +1.000        X2 15868 +5.000
    IP 15867       100      K 15866       101
     N 15864 +0.000        DX 15862 +0.400E-1
    Y1 15860 +9.766E+6     Y2 15858 +9.766E+6
    YS 15856 +9.389E+6     PC 15854 +4.441E+6
   XR1 15852 +1.000       XR2 15850 +5.040
   PCP 15848 +3.755E+5    MSP 15846 +1.763E+12
    MS 15844 +1.136E+13   PSC 15842 +2.557E+6
================================================================
```

## Uwagi
Wynik `POLE CAŁKOWITE=    +4441446.32395` i `SRODEK CIEZKOSCI=   +2557365.58507`. **Rozbieżność: tekst programu `pole calkowite=` (bez `Ł`), wydruk `CAŁKOWITE` z `Ł`** (wydruk z ogonkiem, program bez; tak w druku). Uwaga: wartości w post mortem `PC +4.441E+6`, `PSC +2.557E+6` (zgodne). `K 15866 101`, `IP 15867 100`, `N +0.000`. Zmienna `k` zadeklarowana raz całkowita i drugi raz w `blok(0)`. Brak sieci działań w druku. W wierszu `2)dx=(x2-x1)/ip` kreska minusa zabrudzona (druk).
