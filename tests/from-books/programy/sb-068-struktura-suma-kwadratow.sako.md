# SB-068-struktura-suma-kwadratow

źródło: SB [68–69]
wynik: brak

`BLOK(99):A`, `STRUKTURA(N):A`, `CZYTAJ:N` + `CZYTAJ: *A`, `DRUKUJ(3.3,6):S`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA
CALKOWITE:N,I
CZYTAJ:N
BLOK(99):A
STRUKTURA(N):A
CZYTAJ: *A
S=0
 *) S=S+A(I)*2
POWTORZ:I=0(1)N
LINIA 1
DRUKUJ(3.3,6):S
STOP NASTEPNY
KONIEC:O
```

## Dane
```
DANE
N=2
A= 1.2  3.4  5.6
*
```

## Uwagi
`DANE` bez dwukropka; „A= 1.2  3.4  5.6” z `A=` w wierszu bloku. Opis PDF 69: „zarezerwowano 100 komórek” vs `BLOK(99)`. Suma kwadratów nie wydrukowana
