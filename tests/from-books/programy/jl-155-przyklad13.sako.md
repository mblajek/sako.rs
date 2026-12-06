# JL-155-przyklad13

źródło: JL 155–156 / 157 (komentarz 154)
wynik: maszynowy
porównanie: spacje-luźne

**wszystkie rozkazy bulowskie i oktalne**: `tablica(4):wsp1`, `tablica oktalna(4):b`, `czytaj oktalnie`, `drukuj oktalnie`, formuły bulowskie (`d[-c`, `e[c+d`, `f[c*(-2)`, `g[c*2`, `h[c◊e`), `pisz na beben od 0:*zb`, `czytaj z bebna od 0:*zb`, `idz do rozdzialu:2`, `koniec rozdzialu`, `spacja`, `drukuj(5,3)` i `drukuj(1,5,6)`, `drukuj(4,5,6)`, nadawanie wartości `zb(=i)=0`, `e(=i,=j)=0`, `stop nastepny`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 13.
chowaj slowniki
post mortem:55
translacja
rozdzial:0
calkowite:rob
calkowite:*b,c,d,e,f,g,j,h
tablica(4):wsp1
1.2 1.5 3 5.1 2
*
tablica oktalna(4):b
00000003 00000004 00000005 12300456 00000777
*
blok(4):zb
blok(0):c,d,e,f,g,h,j
1)linia 2
czytaj oktalnie:c
czytaj:*zb
k)negacja
d[-c
k)suma bulowska
e[c+d
k)przesuniecie cykliczne w prawo
f[c*(-2)
k)przesuniecie cykliczne w lewo
g[c*2
k)iloczyn bulowski
h[c◊e
*)drukuj oktalnie:b(j)
spacja 2
powtorz:j=0(1)4
linia 2
*)zb(j)=zb(j)◊wsp1(j)
powtorz:j=0(1)4
drukuj oktalnie:c
spacja
drukuj oktalnie:d
spacja
drukuj oktalnie:e
spacja
drukuj oktalnie:f
spacja
drukuj oktalnie:g
spacja
drukuj oktalnie:h
linia 2
*5)drukuj(5,3):zb(j)
spacja 3
drukuj(1,5,6):zb(j)
linia
powtorz od 5:j=0(1)4
pisz na beben od 0:*zb
idz do rozdzialu:2
koniec rozdzialu
rozdzial:2
calkowite:*b,i,adr,j,*e
blok(4):wsp1
blok(4):b
blok(4):zb
blok(3,5):e
zb(=i)=0
e(=i,=j)=0
e(=i,0)=4
e(=i,5)=6
e(2,=j)=3
czytaj z bebna od 0:*zb
linia
*)drukuj(4,5,6):zb(i)
spacja
powtorz:i=0(1)4
linia
**5)drukuj oktalnie:e(i,j)
spacja 2
powtorz od 5:i=0(1)3
linia
powtorz od 5:j=0(1)5
stop nastepny
idz do rozdzialu:0
koniec:0
```

## Dane
```
43576102
3 5 7 8 9
*
```

## Wynik
```
------------------------------------------------------------
ZAM 41 - SO 141 BCJ(Q) 237/3[?]2 - ZEST 0(C) - 10.5.72(131)/1
|
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 13
|
00.00.00.03  00.00.00.04  00.00.00.05  12.30 04.56  00.00.07.77
|
43.57.61.02 34.20.16.75 77.77.77.77 50.73.74.20 16.77.04.12 43.57.61.0[?]
|
     +3.600   +3.60000
     +7.500   +7.50000
    +21.000   +2.10000E+1
    +40.800   +4.08000E+1
    +18.000   +1.80000E+1
|
    +3.60000        +7.50000        +21.00000        +40.80000        +18.00000
00.00.00.04  00.00.00.04   00.00.00.03   00.00.00.04
00.00.00.00  00.00.00.00   00.00.00.03   00.00.00.00
00.00.00.00  00.00.00.00   00.00.00.03   00.00.00.00
00.00.00.00  00.00.00.00   00.00.00.03   00.00.00.00
00.00.00.00  00.00.00.00   00.00.00.03   00.00.00.00
00.00.00.06  00.00.00.06   00.00.00.03   00.00.00.06
|
|
|
|
========
    PRZYCZYNA ZAKOŃCZENIA PROGRAMU SAKO  STOP NASTEPNY W ROZDZIALE 2 LR= 1325.
    POZOSTALO CZASU: 7999998.
|
========
|
      SŁOWNIK ETYKIET.
|
      5. 1295
|
      POST MORTEM.
|
   WSP1 15862 +3.600     +7.500     +2.100E+1  +4.080E+1
              +1.800E+1
      B 15857      3928330    -2342672    -8388607     7406525
                   -982082
     ZB 15847 +3.600     +7.500     +2.100E+1  +4.080E+1
              +1.800E+1
      E 15823            4           0           0           0
                         0           6           4           0          0
                         0           0           6           3          3
                         3
      I 15822         3      J 15821         5
========
```

## Uwagi
**Najtrudniejszy test.** Nagłówek wydruku `BCJ(Q) 237/3[?]2 ... 10.5.72(131)/1`; ostatni zapis w wierszu oktalnym `43.57.61.0[?]`. Wynik dla `[`-formuł (`d[-c` itd.) bez przepisu dokładnych kolumn (skan skośny). Dane w druku bez słowa `dane`. Etykiety `*)` bez numeru (puste), `5.` w słowniku etykiet (z kropką; `5.`). Wiersz `1)linia 2` zaczyna etykietą. W druku litera `i` i cyfra `1` mają ten sam kształt, więc `i` w `calkowite:*b,i,adr,j,*e` i `zb(=i)` jest odczytem [?]. Program w dwóch częściach (155 i 156) połączony w jeden plik; `koniec rozdzialu` kończy rozdział 0, `koniec:0` — rozdział 2. W `.wynik` tabela `B` w post mortem to liczby całkowite ze znakiem (`3928330 -2342672 -8388607 7406525 -982082`), co pokazuje, że tablica oktalna `b` jest czytana jako \*całkowite.
