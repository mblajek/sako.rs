# G-zmiennoprzecinkowe-niepewne

źródło: G 117
wynik: w tekście
porównanie: spacje-luźne

`DRUKUJ (a1,a2,a3) : b1`, przypadki trzeci (liczba mieści się w polu) z niepewnymi odstępami w druku.

## Kod 1
```
DRUKUJ (4,2,4) : 123.4567
```

W druku `␣ +123.46 ␣␣␣␣`. Litera `E` bywa w druku podobna do `B`.

## Wynik 1
```
 +123.46    |
```

## Kod 2
```
DRUKUJ (3,2,0) : 0.002
```

W druku `␣ ␣+0.00 ␣␣␣␣`.

## Wynik 2
```
  +0.00    |
```

## Uwagi
Spacje [?] w obu wydrukach (zwykłe spacje wymieszane ze znakiem `␣`).
