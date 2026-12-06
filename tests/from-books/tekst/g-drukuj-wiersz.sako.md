# G-drukuj-wiersz

źródło: G 127–128
wynik: w tekście
porównanie: ścisłe

`DRUKUJ WIERSZ`, przypadki błędne.

## Kod 1
```
BLOK (10) : A,B
DRUKUJ WIERSZ : A
```

(B całkowite wg źródła.)

## Błąd 1
```
A ułamkowy
```

## Kod 2
```
DRUKUJ WIERSZ : *A,B
```

## Błąd 2
```
gwiazdka przed nazwą bloku
```

## Kod 3
```
B (=I) = 48
DRUKUJ WIERSZ : B
```

## Błąd 3
```
brak NL kończącego wiersz
```

## Uwagi
Program `G-127-drukuj-wiersz-120` (wydruk 120 cyfr `1` + NL) jest w `programy/`. W przypadku 1 źródło mówi „B całkowite”, ale nie podaje deklaracji, więc jej nie dopisano [G 128].
