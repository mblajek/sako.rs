# JL-119-przyklad04

źródło: JL 119 / 120
wynik: maszynowy
porównanie: spacje-luźne

`opisz program`, `nazwa:przyk4`, `gdy b(k)]0:5,inaczej 3`, `skocz do`, etykieta `1p`, `struktura(n-1)`, dwa `tekst:`; **wydruk `OPISZ PROGRAM`** (opis rozdziału i programu)

## Kod
```
p:sako,program;
wy:0=pdw(dx,ddx1);
t:przyklad nr 4.
opisz program
nazwa:przyk4
translacja
rozdzial:3
calkowite:k,n
blok(1499):b
10)czytaj:n
struktura(n-1):b
czytaj:*b
n=n-1
su=0
sd=0
*1p)gdy b(k)]0:5,inaczej 3
5)sd=sd+b(k)
skocz do 77
3)su=su+b(k)
77)powtorz od 1p:([?]=0(1)n
linia 5
tekst:
s u m a   l i c z b   d o d a t n i c h =
drukuj(10.5):sd
linia
tekst:
s u m a   l i c z b   u j e m n y c h =
drukuj(10.5):su
linia 3
stop 10
koniec:3
```

## Dane
```
7
-5.2 2.5 -100.1 7125.4 -7.3
100.5314 -6.542
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/58
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 4
|
|
|
|
|
|
|
|
|
OPIS   ROZDZIALU:     3
|
DLUGOSC ROZDZIALU=    929
DLUGOSC POLA ZMIENNYCH=  3007
POLE WOLNE ZACZYNA SIE   OD 2134
POLE ZMIENNYCH ZACZYNA SIE   OD12865
POLE WOLNE=    10731
|
|
|
|
    PROGRAM SAKO
|
NAZWA   PRZYK4
LICZBA ROZDZIALOW    1
NA BEBNIE
WOLNY BEBEN41052
DLUGOSC PROGRAMU  929
DLUGOSC SEKCJI START  403
MAX ADRES PAO15872
WYMAGANY BEBEN    0
|
|
|
|
|
|
S U M A   L I C Z B   D O D A T N I C H =     +7228.43140
S U M A   L I C Z B   U J E M N Y C H =       -119.14200
```

## Uwagi
**Literówka/nieczytelność w druku programu: `powtorz od 1p:([?]=0(1)n`** (w miejscu zmiennej pętli odczyt niepewny `[?]`; z kontekstu `k`). `struktura(n-1)` stoi przed `n=n-1` (w przykładzie 3 odwrotnie). `su`, `sd` niezadeklarowane. Wynik: dodatnie `+7228.43140`, ujemne `-119.14200`. Wydruk nie ma „PRZYCZYNY ZAKONCZENIA” (brak `zako`). Etykieta `1p` i `5)`, `3)`, `77)`.
