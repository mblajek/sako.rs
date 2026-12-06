# SB-formaty

źródło: SB 37–38
wynik: w tekście
porównanie: ścisłe

`DRUKUJ` w SB (parametry pola z kropką dziesiętną zamiast przecinka). Wartość `Y` nie jest podana, więc przypadki bez Wyniku sprawdzają tylko tłumaczenie.

## Kod 1
```
DRUKUJ (5.2) : Y
```

Znak, 5 cyfr, kropka, 2 cyfry = 9 miejsc [SB 37].

## Kod 2
```
CALKOWITE : Y
DRUKUJ (3) : Y
```

Y całkowite: znak i 3 cyfry = 4 miejsca. Deklaracja `CALKOWITE : Y` dodana według tekstu źródła („Y całkowite”).

## Kod 3
```
CALKOWITE : Y
DRUKUJ (3.0): Y
```

## Błąd 3
```
błąd: dla zmiennej całkowitej tylko jeden parametr pola; kod błędu nie podany
```

## Kod 4
```
DRUKUJ (3.4,5):Y
```

3 miejsca przed kropką, 4 po, co najmniej 5 cyfr znaczących; przy przekroczeniu postać `znak ułamek E znak liczba` + dwie spacje, razem 3+4+8 = 15 miejsc [SB 38].

## Uwagi
Kod błędu w przypadku 3 nie podany [SB 38]; deklaracja `CALKOWITE : Y` w przypadkach 2–3 dodana według tekstu źródła.
