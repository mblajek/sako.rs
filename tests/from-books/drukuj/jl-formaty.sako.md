# JL-formaty

źródło: JL 95–97
wynik: w tekście
porównanie: spacje-luźne

`DRUKUJ` z rysunków tabulogramów w JL. Wydruki to rysunki komórek przepisane jako ciągi znaków, więc odstępy są przybliżone.

## Kod 1
```
CALKOWITE : Z1
Z1 = -232
DRUKUJ (5) : Z1
```

Zakładana wartość `Z1` = −232 (tekst nie podaje jej wprost, wynika z rysunku): przypisanie i deklaracja dodane według tekstu źródła. Rysunek: 6 komórek (5 miejsc + 1 na znak), cyfry wyrównane do prawej, trzy puste komórki. Tekst: „Rozkaz ten nie powoduje wydruku znaku +, lecz rezerwuje dla niego jedno miejsce”.

## Wynik 1
```
   -232
```

## Kod 2
```
AZ = 33.82
WH = -168.333
DRUKUJ (3.4) : AZ, WH
```

`AZ = 33.82`, `WH = -168.333` (przypisania dodane według tekstu). Tekst: „(1 + 3 + 1 + 4) × 2 = 18 miejsc”.

## Wynik 2
```
+33.8200-168.3330
```

## Kod 3
```
A = 5.1257
DRUKUJ (2,3,5) : A
```

Zmienny przecinek. `A = 5.1257` (przypisanie dodane według tekstu).

## Wynik 3
```
51.257 E - 01
```

## Uwagi
- Przypadek 2: rysunek ma 17 znaków, tekst mówi o 18 miejscach, więc w pierwszym polu prawdopodobnie brakuje wiodącej pustej komórki (` +33.8200-168.3330`) [niepewność] [JL 96].
- Przypadek 3: zapis pozycyjny z rysunku książki, bez pewności co do spacji; wydruki maszynowe z `E+n` zob. `JL-147-przyklad11` (`+19999839.700E+1`) [JL 97].
- Pominięto `DRUKUJ (3.4) : B` [JL 96]: rysunek ma dwa wiersze (`+333.3378`, ` +22.53  `), ale wartości `B` nie podano w tekście. Wiersz 2 (liczba 22,53, bez zer końcowych) jest sprzeczny z wydrukami maszynowymi JL (`+0.03308` przy `(4.5)`, `+6.613` przy `(5.3)`), które mają zera końcowe [niepewność]. Przy przekroczeniu rezerwy `I` maszyna drukuje liczbę w zmiennym przecinku.
