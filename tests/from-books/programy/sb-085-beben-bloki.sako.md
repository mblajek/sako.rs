# SB-085-beben-bloki

źródło: SB [85–86]
wynik: brak

pętle po rozdziałach: `PISZ NA BEBEN OD K : *A`, `CZYTAJ Z BEBNA OD K : *A`, zagnieżdżone `POWTORZ`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1);
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

ROZDZIAL : 1
CALKOWITE : K
BLOK (199) : A
*) CZYTAJ : *A
PISZ NA BEBEN OD K : *A
POWTORZ : K=0(400)1600
IDZ DO ROZDZIALU : 2

ROZDZIAL : 2
CALKOWITE : K,L
BLOK (199): A
S=0
*) CZYTAJ Z BEBNA OD K : *A
*) S=S+A(L)
POWTORZ : L=0(1)199
POWTORZ : K=0(400)1600
DRUKUJ(5.5) : S
STOP NASTEPNY
KONIEC:1
```

## Dane
```
DANE:
1.7 41.2 6.02 45.7 0.1 0.65 1. 78.
647. 2.5 30. 9.9 0.004 -2. -74. itd.
*
```

## Uwagi
Dane **niekompletne w źródle** (`itd.`) — test na pełnym zestawie 1000 liczb niemożliwy. W tekście: „5×200” liczb a `K=0(400)1600` (5 grup); suma w tekście Σ od 0 do 1000 z indeksem `a_1` [?]
