# JL-postac-danych

źródło: JL 93–94
wynik: w tekście
porównanie: ścisłe

Postać danych dla `CZYTAJ` w JL. Źródło nie podaje wydruków.

## Kod 1
```
CZYTAJ : X, Y, Z
```

Zmienne proste całkowite w kolumnie.

## Dane 1
```
5
6
7
```

## Kod 2
```
CZYTAJ : X, Y, Z, WZ, ZH, BC
```

Liczby całkowite bez kropki i ułamkowe z kropką.

## Dane 2
```
5
6
7
20.53
-68.25
-35.503
```

## Uwagi
- Przypadek 2: źródło podaje liczby `5 6 7` oraz `20.53`, `-68.25`, `-35.503`; układ w wierszach odtworzono wg opisu [?] [JL 93]; każda liczba w osobnym wierszu, bo zmienna prosta wymaga osobnego wiersza [G 130] (07 §4.2).
- Pominięto przykład z blokiem (`CZYTAJ : * A`, dane `15 7 8 50 1203` w wierszu, potem `*` w osobnym wierszu): źródło nie podaje deklaracji bloku [JL 94].
- Pominięto `CZYTAJ WIERSZ : TYT` i `CZYTAJ WIERSZ : W1, W2` z `DRUKUJ WIERSZ : TYT` [JL 94, 97]: brak deklaracji bloków. Wydruk `OBLICZANIE MACIERZY ROWNAN.` ma w druku kropkę, której nie ma w danych (rozbieżność druku).
