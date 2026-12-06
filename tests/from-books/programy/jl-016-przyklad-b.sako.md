# JL-016-przyklad-B

źródło: JL 16 (druk 17)
wynik: brak

pełny program „przykładu B” z rozdz. 3 (`W = A x B x (Z - H1)^6 / (C x 12 x A x B)`) w składni „podręcznikowej”: `ROZDZIAŁ`, `CAŁKOWITE`, `x` jako mnożenie, `*` jako potęga, `DRUKUJ /5.2/ :`, `STOP NASTĘPNY`, `GDY LO > N : 6, INACZEJ 7`

## Kod
```
ROZDZIAŁ       :  0
CAŁKOWITE      :  SK, N, LO, K
BLOK (0)       :  N, LO, K
BLOK (0)       :  W, A, B, C, H1, Z
1) CZYTAJ      :  N
   LO = 1
2) CZYTAJ      :  A, B, C, Z, H1
3) W = (A x B/C x((Z-H1) * 6)/(12 x A x B)
4) DRUKUJ /5.2/ : W
   LO = LO + 1
5) GDY LO > N : 6, INACZEJ 7
6) STOP NASTĘPNY
7) SKOCZ DO 2
8) KONIEC      :  0
```

## Uwagi
**Nie jest przykładem z maszyny**, lecz ilustracją z rozdz. 3 (z polskimi literami i wielkimi literami). **Błędy druku zachowane**: wiersz 3 `W = (A x B/C x((Z-H1) * 6)/(12 x A x B)` ma o jeden nawias otwierający więcej niż zamykających; `DRUKUJ /5.2/` zamiast `DRUKUJ (5.2)`; mnożenie `x` zamiast `◊`. Prawdopodobnie przykład niezdatny do uruchomienia; może posłużyć jako test na błąd składni (numer błędu translatora `39`, „brak nawiasu zamykającego”) [niepewność, źródło nie wskazuje].
