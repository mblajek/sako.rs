# G-calkowite

źródło: G 111–113
wynik: w tekście
porównanie: ścisłe

`DRUKUJ (a1) : b1` dla liczb całkowitych. Pole ma a1+1 pozycji (znak: spacja dla plusa, `-` dla minusa). Brak miejsca: liczba drukowana w minimalnej liczbie pozycji. Przypadki 6–8 są błędne.

## Kod 1
```
DRUKUJ (3) : 5
```

## Wynik 1
```
   5
```

## Kod 2
```
DRUKUJ (4) : 5,17,-241,-
4321,100
```

Lista z przeniesieniem znakiem `-`, czyli 5, 17, -241, -4321, 100.

## Wynik 2
```
    5   17 -241 4321  100
```

## Kod 3
```
DRUKUJ (1) : -4, 125, 3456, - 1234
```

Pole 2 pozycje, większe liczby wypisane minimalnie, bez odstępów.

## Wynik 3
```
-4 125 3456-1234
```

## Kod 4
```
DRUKUJ (100) : 1234
```

a1>50 traktowane jako 50: 51 pozycji, liczba 1234 poprzedzona 47 spacjami.

## Wynik 4
```
                                                1234
```

## Kod 5
```
CALKOWITE : A,B
B=12
A=3
DRUKUJ (A) : 5+B
```

Parametr a1 jako zmienna całkowita (A=3). Zostanie obliczona wartość 5+B = 17 i wydrukowana w polu a1+1 = 4 pozycji. Wydruk nie jest podany literalnie, więc brak sekcji Wynik. Przypisania `B=12`, `A=3` według tekstu źródła (w druku zastąpione kreskami `...`).

## Kod 6
```
DRUKUJ (D) : 4
```

## Błąd 6
```
D ułamkowe (parametr musi być całkowity)
```

## Kod 7
```
A = 4321
DRUKUJ (5) : A
```

## Błąd 7
```
A ułamkowe (zmienna niezadeklarowana CALKOWITE); dobrze by było DRUKUJ (5) : 4321
```

## Kod 8
```
DRUKUJ (5) : 8000 000 + 7000 000
```

## Błąd 8
```
wyrażenie przekracza zakres, wskaźnik nadmiaru TAK, wydruk błędny
```

## Uwagi
- Przypadek 2: **[?]** w druku przy 4321 brak minusa mimo listy `-4321`; wg reguły pola (5 pozycji) powinno być `-4321`. Zachowane jak w druku [G 112].
- Przypadek 8: odstęp w liczbie w druku [?] [G 113].
- Przypadek 7 (dobra wersja `DRUKUJ (5) : 4321`) i `DRUKUJ (3.0): Y` (SB, nie G) pominięto: pierwsza jest zwykłym zdaniem bez wydruku w źródle, druga leży w pliku `sb-formaty`.
