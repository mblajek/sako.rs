# SB-czytaj

źródło: SB 32–36
wynik: w tekście
porównanie: ścisłe

`CZYTAJ` i postać danych w SB. Źródło nie podaje wydruków.

## Kod 1
```
CZYTAJ : A, B, C
```

## Dane 1
```
DANE:
C=1.
B=-3.
A=2.
```

„Wprowadziłby A=1., B=-3., C=2.”: komentarze nie odgrywają roli, liczy się porządek [SB 35–36].

## Kod 2
```
CALKOWITE : A,B
CZYTAJ : A,B,C
```

## Dane 2
```
DANE:
A=1
B=-3
C=2.
```

A i B całkowite, C ułamkowe; wymaga `CALKOWITE : A,B` przed `CZYTAJ : A,B,C` [SB 36].

## Kod 3
```
A = 1
B = -3
C = 2
CALKOWITE : A, B, C
```

Wersja „źle”.

## Błąd 3
```
rozkaz CALKOWITE musi być przed użyciem zmiennej
```

## Uwagi
Kod błędu w przypadku 3 nie podany [SB 32]. Arkusz `DANE` / `A = 1.` / `B = -3.` / `C = 2.` z programem `SB-034-czytaj-abc` jest w `programy/`; w tekście ten sam arkusz bez znaków `=` (`1.`, `-3.`, `2.`) [SB 34].
