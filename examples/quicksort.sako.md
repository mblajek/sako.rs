# Quicksort z jawnym stosem

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Sortowanie rosnące bez rekurencji: stos przedziałów w blokach `SL` i `SR`. Pokazuje wzorzec stosu, `CZYTAJ : A(K)` (jedna liczba na wiersz) i `DRUKUJ (4.1)`.

## Kod
```
K) quicksort z jawnym stosem
CALKOWITE : N,I,J,L,R,S,K
BLOK (50) : A,SL,SR
CZYTAJ : N
*) CZYTAJ : A(K)
POWTORZ : K=0(1)N-1
SL(0)=0
SR(0)=N-1
S=1
10) GDY S = 0 : 20, INACZEJ 11
11) S=S-1
L=SL(S)
R=SR(S)
GDY R > L : 12, INACZEJ 10
12) P=A(R)
I=L
J=L
13) GDY P > A(J) : 14, INACZEJ 15
14) T=A(I)
A(I)=A(J)
A(J)=T
I=I+1
15) J=J+1
GDY R > J : 13, INACZEJ 16
16) T=A(I)
A(I)=A(R)
A(R)=T
SL(S)=L
SR(S)=I-1
S=S+1
SL(S)=I+1
SR(S)=R
S=S+1
SKOCZ DO 10
20) TEKST :
POSORTOWANE
LINIA
*) DRUKUJ (4.1) : A(K)
POWTORZ : K=0(1)N-1
LINIA
STOP NASTEPNY
KONIEC
```

## Dane
```
8
5
3
9
1
5
7
2
8
```

## Wynik
```
POSORTOWANE
   +1.0   +2.0   +3.0   +5.0   +5.0   +7.0   +8.0   +9.0
|
```
