# G: wydruki maszynowe translatora ZAKO

źródło: G 287–289

Dokument referencyjny, nie test: wydruki maszynowe translatora (przyczyny zakończenia programu i post mortem). W źródle nie ma programu, który je wytworzył.

Wszystkie trzy wydruki to jedyne w G wydruki z prawdziwej maszyny (nie z tekstu). Odstępy odczytane ze skanu są przybliżone, możliwe drobne przesunięcia kolumn. Numery przyczyn zakończenia > 500: Dodatek L; 0 i 62: opis błędów etapu wykonania (Dodatek H); 63 = wykonało się STOP bez POST MORTEM [G 287].

Przykład 1 [G 287]:

```
======================================================================
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO  514 W ROZDZIALE ..............
0 LR = 1563.
POZOSTALO CZASU: 7999993
======================================================================
```

Przykład 2 [G 287] (przed pierwszą linią w druku `****…BK`: tekst sygnalizujący błąd wykonania, „nie jest wypisywany przez ZAKO” [G 288]):

```
======================================================================
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO 62 W ROZDZIALE ................
0 LR = 2798.
POZOSTALO CZASU: 8000000.
======================================================================
.....................................................................
```

Przykład 3 [G 288–289] — STOP NASTEPNY z słownikami i post mortem:

```
======================================================================
PRZYCZYNA ZAKONCZENIA PROGRAMU SAKO STOP NASTEPNY ..................
W ROZDZIALE 0 LR = 1593. POZOSTALO CZASU: 7999993.
======================================================================
......................................................................

SLOWNIK ETYKIET

7 1262  4 1289  5 1299  6 1309  1 1314  3 1503
PODPROGRAM * STR  1594
PODPROGRAM * PDM  1710
2 1757     1N 1763     1WR 1810


POST MORTEM
W  766   0       0       0       0
         0       7       3       0
M  7036  12      2       1       1
         5       1       2       1
IL 7035  3  KH 7034   3   NR 7033        185
WY 7031  1  Z  7030  64   S  7029    1590093
J  7027  1  PTW 7025+8.926  PCH 7023  +6.409E+1

PODPROGRAM * STR
I    1596    23704    220312
WYS  1598    23704    220312
KOH  1600    23704    220312
PODPROGRAM * PDM
A   1712     7036     4201340    +2.859E+45
W   1714     7666     4201970    +2.860E+45
N   1716       70         70
IL  1718        3          3
KH  1720        0          0
NR  1722      185        185
PL  1724        1          1
WY  1726        1          1
Z   1728     7030     4201334    +2.859E+45
I   6814       13
S2  6812    +3.400
======================================================================
......................................................................
```

