# G-beben

źródło: G 153–156
wynik: w tekście
porównanie: ścisłe

Bęben z G. Źródło nie podaje wydruków.

## Kod 1
```
BLOK (3) : A,B
PISZ NA BEBEN OD 0 : C,*B, A
```

`C` na miejsca 0 i 1, `B` na 2..9, `A` na 10–11 [G 153].

## Kod 2
```
BLOK (2) :A,I
PISZ NA BEBEN OD 1000 : *A,*I
```

`A` zajmie 6 miejsc, `I` 3 miejsca, wolne miejsce będzie miało adres 1009 [G 154].

## Kod 3
```
PISZ NA BEBEN OD J/2 : *A
```

## Błąd 3
```
adres ułamkowy
```

## Kod 4
```
CZYTAJ Z BEBNA OD O : C,* B,A
```

Pobierze wartości zapisane zdaniem z przypadku 1. W druku litera `O` zamiast cyfry 0 [?] [G 155].

## Uwagi
Pominięto: `PISZ NA BEBEN OD - 127` (adres ujemny, błędne; źródło nie podaje listy) [G 154]; `STRUKTURA (2◊4 -1): E` / `CZYTAJ Z BEBNA OD O : *E` (bez `BLOK`) [G 156].
