# Sito Eratostenesa

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Blok całkowity `S`, `GDY` jako pętla z etykietami, mnożenie `◊`, wydruk po 8 liczb w wierszu.

## Kod
```
K) sito Eratostenesa
CALKOWITE : N,I,J,S,K
BLOK (200) : S
CZYTAJ : N
*) S(I)=1
POWTORZ : I=0(1)N
S(0)=0
S(1)=0
I=2
1) GDY I*2 > N : 5, INACZEJ 2
2) GDY S(I) = 0 : 4, INACZEJ 3
3) J=I◊I
9) S(J)=0
J=J+I
GDY J > N : 4, INACZEJ 9
4) I=I+1
SKOCZ DO 1
5) TEKST :
LICZBY PIERWSZE DO
SPACJA 1
DRUKUJ (3) : N
LINIA 2
K=0
*) GDY S(I) = 1 : 6, INACZEJ 8
6) DRUKUJ (4) : I
K=K+1
GDY K = 8 : 7, INACZEJ 8
7) LINIA
K=0
8) POWTORZ : I=2(1)N
LINIA
STOP NASTEPNY
KONIEC
```

## Dane
```
50
```

## Wynik
```
LICZBY PIERWSZE DO   50

    2    3    5    7   11   13   17   19
   23   29   31   37   41   43   47
|
```
