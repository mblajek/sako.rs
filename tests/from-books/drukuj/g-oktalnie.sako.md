# G-oktalnie

źródło: G 138–139
wynik: w tekście
porównanie: ścisłe

`DRUKUJ OKTALNIE`.

## Kod 1
```
DRUKUJ OKTALNIE : (16 + 9) ◊ 2
```

Liczba całkowita 50: 8 cyfr, 11 pozycji.

## Wynik 1
```
00.00.00.62
```

## Kod 2
```
DRUKUJ OKTALNIE : 1.0
```

Liczba ułamkowa: 23 pozycje.

## Wynik 2
```
20.00.00.00.00.00.00.01
```

## Kod 3
```
CALKOWITE : I,J
BLOK (2) : A,I
DRUKUJ OKTALNIE : 9,2
```

W druku wydruk `00.00.00.1100.00.00.02` (cztery cyfry w jednej grupie, błąd druku; spodziewane `00.00.00.11` i `00.00.00.02`), dlatego bez sekcji Wynik.

## Kod 4
```
CALKOWITE : I,J
BLOK (2) : A,I
DRUKUJ OKTALNIE : A,I
```

Źródło nie podaje wydruku. Deklaracje wzięte z przykładu poprzedniego.

## Kod 5
```
DRUKUJ OKTALNIE : * A
```

## Błąd 5
```
*A nie jest wyrażeniem
```

## Kod 6
```
DRUKUJ OKTALNIE : 77.77.02
```

## Błąd 6
```
argument logiczny, nie arytmetyczny
```

## Uwagi
**[?]** Przypadek 3: „1100” w druku [G 139]. W przypadku 4 deklaracje `CALKOWITE : I,J` i `BLOK (2) : A,I` powtórzone według poprzedniego przykładu w źródle.
