# G-zmiennoprzecinkowe

źródło: G 115–117
wynik: w tekście
porównanie: ścisłe

`DRUKUJ (a1,a2,a3) : b1`. Pole = a1+a2+2+4 (a2≠0) lub a1+1+4 (a2=0); 0 ≤ a3 ≤ a1+a2, a3 ≤ 12 (znaki nierówności w druku wytarte [?]).

## Kod 1
```
DRUKUJ (3,2,4) : 12345.67
```

Przypadek pierwszy: liczba za duża.

## Wynik 1
```
+123.46E+2 |
```

## Kod 2
```
DRUKUJ (3,2,4) : 0.1234567
```

Przypadek drugi: liczba za mała.

## Wynik 2
```
 +12.35E-2 |
```

## Kod 3
```
DRUKUJ (4,2,7) : 4321
```

## Błąd 3
```
a3 = 7 większe od a1+a2 = 6
```

## Kod 4
```
DRUKUJ (4,2,-1) : 4321
```

## Błąd 4
```
a3 mniejsze od 0
```

## Uwagi
Przypadki o niepewnych odstępach są w `g-zmiennoprzecinkowe-niepewne`. Pominięto przypadek `DRUKUJ (3,2,4) : +12345,-12, 1` z wydrukiem `+123.45E+2␣|␣␣-12.00␣␣␣␣|␣+10.00E-1␣`: **[?]** w druku kreska `|` między liczbami (prawdopodobnie znacznik autora, nie wydruk), a `+123.45` mimo że 12345.67 dałoby `.46` (dane to 12345, całkowite zamieniane na ułamkowe) [G 117].
