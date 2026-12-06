# JL-106-przyklad01

źródło: JL 106 / 107 (komentarz 108)
wynik: maszynowy
porównanie: spacje-luźne

najprostszy program: `blok(0)`, `czytaj`, `z=a◊b/c`, `linia 5`, `tekst:`, `drukuj(4.5)`, `stop 1`; zakończenie z `ZAKO`

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 1.
translacja
rozdzial:0
blok(0):a,b,c,z
1)czytaj:a,b,c
z=a◊b/c
linia 5
tekst:
z=
drukuj(4.5):z
stop 1
koniec:0
```

## Dane
```
2.1535
1.54
100.25
```

## Wynik
```
------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(C) - 5.5.72(126)/23
SUPERVISOR = SVC    PAO = 15872  , BEB = 42384
|
PRZYKLAD NR 1
|
|
|
Z=   +0.03308
|
|
|
================================================================
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 63 LR= 1232.
    POZOSTALO CZASU: 7999999.
|
================================================================
|
================================================================
```

## Uwagi
Komentarz mówi `DRUKUJ (4.1)`, program ma `(4.5)` (druk). Wydruk: `Z=   +0.03308` (2.1535·1.54/100.25 = 0.033080…). `PRZYCZYNA ZAKONCZENIA ... 63` bez słownika i post mortem, bo brak `chowaj slowniki`/`post mortem`. Skan krzywy i blady [?] wg rozpoznania.
