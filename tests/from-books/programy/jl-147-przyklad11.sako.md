# JL-147-przyklad11

źródło: JL 147 / 148 (komentarz 149)
wynik: maszynowy
porównanie: spacje-luźne

**`skocz wedlug nrw:4,5,6`** (dwukrotnie), potęgowanie `x(k)*5`, trzy funkcje, `tekst wierszy 2:` (dwa wiersze tekstu), `drukuj(8.3):x(k),y(k)`, wielokrotny `stop 1` (program wznawiany z etykiety 1), **czołówka `p:sako,program,program,program,zako;`** (trzykrotne `program`); **liczby nie mieszczące się w polu** (druk w zmiennym przecinku `+19999839.700E+1`)

## Kod
```
p:sako,program,program,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 11.
translacja
rozdzial:0
calkowite:nrw,k,n
blok(99):x,y,z,w
blok(0):nrw,k,n
1)czytaj:n
n=n-1
struktura(n):x
2)czytaj:*x
21)czytaj:nrw
*3)skocz wedlug nrw:4,5,6
4)y(k)=(x(k)*5)-4◊(x(k)*3)
skocz do 7
5)z(k)=2◊(x(k)*8)-16◊x(k)◊x(k)-3
skocz do 7
6)w(k)=16◊(x(k)*7)-4◊(x(k)*3)+28
7)powtorz od 3:k=0(1)n
linia 2
8)skocz wedlug nrw:9,10,11
9)tekst wierszy 2:
f u n k c j a  y
----------------
linia 2
*91)drukuj(8.3):x(k),y(k)
linia
powtorz od 91:k=0(1)n
stop 1
10)tekst wierszy 2:
f u n k c j a  z
----------------
linia 2
*101)drukuj(8.3):x(k),z(k)
linia
powtorz od 101:k=0(1)n
stop 1
11)tekst wierszy 2:
f u n k c j a  w
----------------
linia 2
*111)drukuj(8.3):x(k),w(k)
linia
powtorz od 111:k=0(1)n
stop 1
koniec:0
```

## Dane
```
10
1 3 5 7 8 9 10 11 6 20
*
0
10
1 3 5 7 8 9 10 11 6 20
*
1
10
1 3 5 7 8 9 10 11 6 20
*
2
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(C) - 5.5.72(126)/26
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 11
|
F U N K C J A  Y
----------------
|
       +1.000       -3.000
       +3.000     +135.000
       +5.000    +2625.000
       +7.000   +15435.000
       +8.000   +30720.000
       +9.000   +56133.000
      +10.000   +96000.000
      +11.000  +155727.000
       +6.000    +6912.000
      +20.000 +3168000.000
|
|
F U N K C J A  Z
----------------
|
       +1.000      -17.000
       +3.000   +12975.000
       +5.000  +780847.000
       +7.000+11528815.000
       +8.000+33553405.000
       +9.000+86092143.000
      +10.000+19999839.700E+1
      +11.000+42871582.300E+1
       +6.000 +3358653.000
      +20.000+51199993.597E+3
|
|
F U N K C J A  W
----------------
|
       +1.000      +40.000
       +3.000   +34912.000
       +5.000 +1249528.000
       +7.000+13175344.000
       +8.000+33552412.000
       +9.000+76524616.000
      +10.000+15999602.800E+1
      +11.000+31178944.000E+1
       +6.000 +4478140.000
      +20.000+20479968.028E+3
|
|
================================================================
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 63 LR= 1421.
    POZOSTAŁO CZASU: 7999998.
|
================================================================
```

## Uwagi
Brak słownika etykiet i post mortem (brak `chowaj slowniki`). Wydruk „PRZYCZYNA ... 63”. Kolumny w przybliżeniu; wiersze z polem przepełnionym drukują się bez odstępu (`+7.000+11528815.000`). W `POZOSTAŁO` litera `Ł` z kreską. `x(k)*5`, `*8`, `*3`, `*7`: znak potęgowania i gwiazdka pętli to ten sam glif. W wierszu `6)` w druku zabrudzenie przypominające dodatkowy nawias. **Funkcja `z`: `2◊(x(k)*8)-16◊x(k)◊x(k)-3`** (w zadaniu `-16x²`; zgodne). W wierszu x=3 funkcji w przed `+34912.000` jest ślad (kropka) w druku. Najcenniejszy test formatu `DRUKUJ(I.J)`.
