# G-stalo-przecinkowe

źródło: G 113–115
wynik: w tekście
porównanie: ścisłe

`DRUKUJ (a1,a2) : b1`. Pole: znak + a1 cyfr + (kropka + a2 cyfr); a2=0: bez kropki, a1+1 pozycji; inaczej a1+a2+2. Zaokrąglenie. Zera nieznaczące zamieniane na spacje, jedno zero gdy część całkowita = 0.

## Kod 1
```
DRUKUJ (3,2) : 24.789
```

## Wynik 1
```
 +24.79
```

## Kod 2
```
DRUKUJ (3,2) : -1.744
```

## Wynik 2
```
  -1.74
```

## Kod 3
```
DRUKUJ (3,2) : 0.002
```

## Wynik 3
```
  +0.00
```

## Kod 4
```
DRUKUJ (3,2) : 7
```

Całkowite sprowadzone do ułamkowego.

## Wynik 4
```
  +7.00
```

## Kod 5
```
CALKOWITE : I,J
BLOK (7) : A,B
DRUKUJ (I+1,J) : A,B (3)
```

Zdanie `A,B (3)`: lista z nazwą bloku bez indeksu i zmienną indeksowaną (element 3 bloku B). Źródło nie podaje wydruku.

## Kod 6
```
DRUKUJ (1,2) : 23.7
```

Liczba nie mieści się w polu: wydruk wykładniczy.

## Wynik 6
```
+2.37E+1 |
```

## Kod 7
```
DRUKUJ (1,2) : 9.995
```

Jak wyżej, „gdyż po zaokrągleniu argument równy będzie 10.00”. Źródło nie podaje wydruku literalnie (wg wzoru `+1.00E+1␣`).

## Kod 8
```
DRUKUJ (A,2) : 3.45
```

## Błąd 8
```
A ułamkowe
```

## Uwagi
- Pominięto `DRUKUJ (4,2) : (5 + PWK(5 ◊ 5 - 4 ◊ 1 ◊ 6)) /2` (jest w `programy/g-114-drukuj-pierwiastek`) oraz `DRUKUJ (4,3) : (-B + PWK (B*2 - 4 ◊ A ◊ C))/(2 ◊ A)` (wartości A, B, C nie podane, bez wydruku) [G 115].
- Przypadki z niepewnymi odstępami (`(3,0)`, `(0,3)`, `(20,1)`) są w `g-stalo-przecinkowe-niepewne`.
