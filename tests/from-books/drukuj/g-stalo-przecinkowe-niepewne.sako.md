# G-stalo-przecinkowe-niepewne

źródło: G 114
wynik: w tekście
porównanie: spacje-luźne

`DRUKUJ (a1,a2) : b1`. Przypadki, w których druk źródła miesza znak `␣` i zwykłe spacje, więc liczba spacji jest niepewna. Stąd porównanie spacje-luźne.

## Kod 1
```
DRUKUJ (3,0) : 24.789
```

W druku `   ␣+25` (trzy zwykłe spacje, potem `␣`, potem `+25`).

## Wynik 1
```
    +25
```

## Kod 2
```
DRUKUJ (0,3) : 0.02
```

a1=0: znak tuż przed kropką. W druku `␣ +.020` (`␣`, zwykła spacja, `+.020`).

## Wynik 2
```
  +.020
```

## Kod 3
```
DRUKUJ (20,1) : -3.15
```

Zaokrąglenie -3.15 do -3.2. W druku 19 spacji, potem `␣-3.2`.

## Wynik 3
```
                     -3.2
```

## Uwagi
**[?]** W przypadku 1 wg reguły a1+1 = 4 pozycje, tj. `␣+25`; w druku niejednoznaczne. W przypadku 2 zbędna spacja w druku. W przypadku 3 „19 spacji” w opisie i `␣` w druku dają 19 lub 20 spacji.
