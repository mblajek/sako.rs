# SB-070-silnia

źródło: SB [70–71]
wynik: brak

podprogram z wynikiem całkowitym (`CALKOWITE:N,M,C,SILNIA`), `GDY I=0`, `SKOCZ DO`, pętla `POWTORZ:I=0(1)K`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

TRANSLACJA

CALKOWITE:N,M,C,SILNIA
CZYTAJ:N,M
C=SILNIA(N)/(SILNIA(M)◊SILNIA(N-M))
DRUKUJ(10):C
STOP NASTEPNY
PODPROGRAM;SILNIA(K)
CAŁKOWITE:SILNIA,K,I,J
*)GDY I=0:NASTEPNY,INACZEJ 1
J=1
SKOCZ DO 2
1)J=J◊I
2)POWTORZ:I=0(1)K
SILNIA()=J
WROC
KONIEC:O
```

## Dane
```
10
3
```

## Uwagi
**Wiele niespójności druku zachowanych**: `PODPROGRAM;SILNIA(K)` (średnik), `CAŁKOWITE` z `Ł`, kolejność etykiet `*)`, `1)`, `2)`. Brak `NIWELUJ`. Wynik `C(10,3)=120` wg wzoru, nie wydrukowany. **Kandydat na wynik nieoczywisty — test na rozbieżność druku**
