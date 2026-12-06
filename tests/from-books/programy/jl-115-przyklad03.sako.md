# JL-115-przyklad03

źródło: JL 115 / 116
wynik: maszynowy
porównanie: spacje-luźne

`struktura(n):a`, `czytaj:*a`, pętla sumująca, `drukuj(10.6)`; nagłówek bez `zako` (`p:sako,program;`) i bez `chowaj slowniki`/`post mortem`

## Kod
```
p:sako,program;
wy:0=pdw(dx,ddx1);
t:przyklad nr 3.
translacja
rozdzial:11
calkowite:n,k
blok(1999):a
5a)czytaj:n
n=n-1
struktura(n):a
czytaj:*a
s=0
*1)s=s+a(k)
powtorz od 1:k=0(1)n
linia 5
tekst:
s u m a   e l e m e n t o w   w   b l o k u =
drukuj(10.6):s
stop 5a
koniec:11
```

## Dane
```
10
1 5 7 8.5 5 3 8.1
1000.1 9.5 10.7
*
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(Q) 213/203 - ZEST 0(C) - 4.5.72(125)/61
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 3
|
|
|
|
|
|
|
|
S U M A   E L E M E N T O W   W   B L O K U =     +1057.900000
```

## Uwagi
`s` nie zadeklarowane (brak `blok(0):s`). Wynik `+1057.900000` zgodny z sumą danych. Wydruk bez „PRZYCZYNA…” (brak `zako`). Wydruk krótki, tekst tytułu rozstrzelony wielkimi literami.
