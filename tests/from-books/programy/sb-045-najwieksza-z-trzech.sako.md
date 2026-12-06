# SB-045-najwieksza-z-trzech

źródło: SB [45–46]
wynik: brak

`GDY B ] S : NASTEPNY, INACZEJ 1`, etykiety, szukanie maksimum

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

TRANSLACJA

CZYTAJ : A,B,C
S=A
GDY B ] S : NASTEPNY, INACZEJ 1
S=B
1) GDY C ] S : NASTEPNY,INACZEJ 2
S=C
2) DRUKUJ (5.5) : S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE:
A=120.
B=230.
C=3400.
```

## Uwagi
Czołówka bez `NIWELUJ`
