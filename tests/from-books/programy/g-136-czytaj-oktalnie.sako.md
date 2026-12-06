# G-136-czytaj-oktalnie

źródło: G [136–137]
wynik: brak

`CZYTAJ OKTALNIE`, lista z przeniesieniem `-`, dane oktalne krótkie i długie, `* J`/`* A` bloki

## Kod
```
CALKOWITE : I,J
BLOK (2) : J,A,C
CZYTAJ OKTALNIE : B, * J,-
                   * A,C,I
STOP NASTEPNY
KONIEC
```

## Dane
```
WARTOSC B : 11. 22. 11. 1
DANE DLA J:
   1234.1234  111.222.33  1234
      *
A (0) = 1234567.012
A (1) = 1234
A (2) = 12345.12345.12345.1
      *
C DLA CZYTAJ OKTALNIE JEST ZMIENNA
PROSTA = 12345.12345670
I : 12    KONIEC DANYCH.
```

## Uwagi
**[?]** niespójności druku: `J` zarówno `CALKOWITE` jak i `BLOK (2)`, `C` opisane jako zmienna prosta mimo `BLOK (2) : J,A,C`; wiersz `* A,C,I` z wcięciem (kontynuacja). Wartości w opisie: B=`11.22.11.1`, C=`12345.12345670`, I=`12`
