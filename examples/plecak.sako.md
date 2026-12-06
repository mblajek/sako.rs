# Plecak 0/1 (programowanie dynamiczne)

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Tablica dwuwymiarowa `T(I,J)`, pętle zagnieżdżone, relacja `>=` zapisana przez `J > W(I)-1`, odtworzenie wyboru przedmiotów.

## Kod
```
K) plecak 0/1, programowanie dynamiczne
CALKOWITE : C,N,I,J,W,V,T,A,B,X
BLOK (10) : W,V
BLOK (10,30) : T
CZYTAJ : C,N
*) CZYTAJ : W(I),V(I)
POWTORZ : I=1(1)N
K) wiersz zerowy tablicy
*) T(0,J)=0
POWTORZ : J=0(1)C
*) *) A=T(I-1,J)
GDY J > W(I)-1 : 1, INACZEJ 3
1) B=T(I-1,J-W(I))+V(I)
GDY B > A : 2, INACZEJ 3
2) A=B
3) T(I,J)=A
POWTORZ : J=0(1)C
POWTORZ : I=1(1)N
TEKST :
NAJLEPSZA WARTOSC
DRUKUJ (4) : T(N,C)
LINIA
TEKST :
WYBRANE PRZEDMIOTY (NR, WAGA, WARTOSC)
LINIA
J=C
*) GDY T(I,J) = T(I-1,J) : 5, INACZEJ 4
4) DRUKUJ (3) : I
SPACJA 2
DRUKUJ (3) : W(I)
SPACJA 2
DRUKUJ (3) : V(I)
LINIA
J=J-W(I)
5) POWTORZ : I=N(-1)1
STOP NASTEPNY
KONIEC
```

## Dane
```
10
4
5
10
4
40
6
30
3
50
```

## Wynik
```
NAJLEPSZA WARTOSC   90
WYBRANE PRZEDMIOTY (NR, WAGA, WARTOSC)
   4     3    50
   2     4    40
|
```
