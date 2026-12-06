# JL-oktalnie

źródło: JL 95–96
wynik: w tekście
porównanie: spacje-luźne

`DRUKUJ OKTALNIE` z przykładu w JL. `A` krótka, `B` długa (zmienne bulowskie).

## Kod
```
CALKOWITE : A
A [00024673
B [7152034643215760
DRUKUJ OKTALNIE: A,B
```

## Wynik
```
 00.02.46.73          71.52.03.46.43.21.57.60
```

## Uwagi
Odstępy między polami przepisano z druku; nie są pewne [JL 96]. Deklarację `CALKOWITE : A` dopisano, bo źródło opisuje `A` jako „krótką” (słowo 24-bitowe), a `B` jako „długą” [JL 96]. Przypisania `A [00024673` i `B [7152034643215760` podane w tekście źródła. Dla porównania `CZYTAJ OKTALNIE` czyta `00024674` (krótkie) i `0002473107124562` (długie) [JL 95]; to tylko wartości, bez kodu.
