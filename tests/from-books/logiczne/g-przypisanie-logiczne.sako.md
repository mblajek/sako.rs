# G-przypisanie-logiczne

źródło: G 151
wynik: w tekście
porównanie: ścisłe

Przypisanie logiczne `a [ b`. Liczby oktalne z kropkami co 2 cyfry. Źródło podaje wartości zmiennych w tekście, bez wydruków.

## Kod 1
```
A [ 77.77.77.77.1
```

Obie strony ułamkowe: A = `00.00.00.07.77.77.77.71`.

## Kod 2
```
A [ 77.77
```

Prawa strona całkowita: A = `00.00.77.77.00.00.00.00`.

## Kod 3
```
A (I) [12.30
```

## Błąd 3
```
liczba ułamkowa w liczbie oktalnej; zmienna indeksowana po lewej
```

## Kod 4
```
A [ 19.0
```

## Błąd 4
```
cyfra 9 w liczbie oktalnej
```

## Uwagi
Pominięto zdania z typem zmiennych niepodanym w źródle: `I [ 77` (I = `00.00.00.77`), `I [ 12345670.2` (I = `00.00.00.01`; **[?]** w druku `I. [` z kropką) oraz `I [ -A + (-B)*3 + A◊66.77.77+ (-A + B)*(-1)` (`*(-1)` to przesunięcie o 1 w prawo, nie negacja). Pominięto też wartości samych wyrażeń logicznych (`77 * 3` = 770, `654321 ◊ 777777`, `765.765.40 ◊ 012.345.67` = `000.345.40`, `- 76.54.32.10` = `01234567` i inne) [G 142–148]: nie są zdaniami.
