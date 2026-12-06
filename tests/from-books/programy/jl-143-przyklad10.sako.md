# JL-143-przyklad10

źródło: JL 143 / 144 (komentarz 145)
wynik: maszynowy
porównanie: spacje-luźne

**`podprogram:(st,min,sek)=rad(beta)`**, wywołanie `(alfa,beta,gama)=rad(fi)`, `wroc`, `ent`, `drukuj(10.2)`, `drukuj(10):alfa,beta,gama`, pętla z krokiem ułamkowym `luk=0.(1.)obw`, `tekst wierszy 1`, wydruk tabeli

## Kod
```
p:sako,program,zako;
wy:0=pdw(dx,ddx1);
t:przyklad nr 10.
chowaj slowniki
post mortem:59
translacja
rozdzial:123
calkowite:alfa,beta,gama
blok(0):r,pi,obw,fi,luk
blok(0):alfa,beta,gama
100)strona
linia 2
tekst wierszy 1:
t a b l i c o w a n i e  f u n k c j i  k a t =f(luku)
linia 3
pi=3.141592654
czytaj:r
obw=2◊pi◊r
tekst wierszy 1:
        luk[m]     stopnie     minuty     sekundy
*1)fi=luk/r
(alfa,beta,gama)=rad(fi)
drukuj(10.2):luk
drukuj(10):alfa,beta,gama
linia
powtorz od 1:luk=0.(1.)obw
stop 100
podprogram:(st,min,sek)=rad(beta)
calkowite:st,min,sek
btst=(180/3.141592654)◊beta
st=ent(btst)
btm=(btst-st)◊60
min=ent(btm)
sek=ent((btm-min)◊60+0.5)
wroc
koniec:123
```

## Dane
```
2.5
```

## Wynik
```
----------------------------------------------------------------
ZAM 41 - SO 141 BCP(A) 233/573 - ZEST 0(0) - 5.5.72(126)/25
SUPERVISOR = SVC   PAO = 15872   BEB = 42384
|
PRZYKLAD NR 10
T A B L I C O W A N I E  F U N K C J I  K A T =F(LUKU)
|
   LUK[M]       STOPNIE      MINUTY        SEKUNDY
     +0.00            0            0             0
     +1.00           22           55             6
     +2.00           45           50            12
     +3.00           68           45            18
     +4.00           91           40            24
     +5.00          114           35            30
     +6.00          137           30            36
     +7.00          160           25            41
     +8.00          183           20            47
     +9.00          206           15            53
    +10.00          229           10            59
    +11.00          252            6             5
    +12.00          275            1            11
    +13.00          297           56            17
    +14.00          320           51            23
    +15.00          343           46            29
    +16.00          366           41            35
|
|
|
|
========
    PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  STOP 100 W ROZDZIALE 123 LR= 1302.
    POZOSTALO CZASU: 7999998.
|
========
|
    SLOWNIK ETYKIET.
|
 100  1205         1  1252
PODPROGRAM *RAD   1303
|
    POST MORTEM.
|
   R 15870 +2.500             PI 15868 +3.142
 OBW 15866 +1.571E+1          FI 15864 +6.400
 LUK 15862 +1.600E+1        ALFA 15861      366
BETA 15860        41        GAMA 15859       35
|
PODPROGRAM *RAD
BETA  1305   26214 6710886   +6.400
  ST  1307       366     366
 MIN  1309        41      41
 SEK  1311        35      35
BTST 15857 +3.667E+2    BTM 15852 +4.158E+1
========
```

## Uwagi
Wydruk tabeli: 17 wierszy `LUK` od `+0.00` do `+16.00`, zakończenie `STOP 100`. Kolumny w przybliżeniu (skan skośny). `post mortem` zawiera słownik podprogramu `PODPROGRAM *RAD`. Zmienne `btst`, `btm` niezadeklarowane. Zmienne całkowite podprogramu nazywają się `min` i `sek` (nazwy jak funkcje `MIN`; w podręczniku bez komentarza). Dane po `koniec:123` oddzielone pustym wierszem i słowem `dane`. Nagłówek wydruku: `ZEST 0(0)` (odczyt `0(0)`, w innych `0(C)`).
