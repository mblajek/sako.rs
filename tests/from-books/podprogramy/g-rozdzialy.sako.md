# G-rozdzialy

źródło: G 213–219
wynik: w tekście
porównanie: ścisłe

Programy wielorozdziałowe z G. Źródło nie podaje wydruków.

## Kod 1
```
KONIEC
```

Jednorozdziałowy, start od początku [G 219].

## Kod 2
```
KONIEC  0
```

Równoważne `KONIEC` [G 219].

## Kod 3
```
BLOK (12) : A,B
BLOK ( 7) : C
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
BLOK (12) : A1,B1
BLOK  (7) : C1
```

`A1`, `B1`, `C1` mają przy starcie wartości `A`, `B`, `C` [G 217].

## Kod 4
```
CALKOWITE : A
BLOK (0) : A
A = 2
IDZ DO ROZDZIALU : 1
ROZDZIAL : 1
CALKOWITE : I
BLOK (0) : I
SKOCZ WEDLUG I : 1A, 1C, 1D
```

I = 2, więc wykona się zdanie 1D (lista numerowana od 0) [G 218].

## Uwagi
Pominięto: szkielety z `...` zamiast zdań (`ROZDZIAL : 1` … `ROZDZIAL : 25` …, `ROZDZIAL : 0` … `KONIEC`, `PODPROGRAM : F (A,B)` … `WROC`, pierwszy rozdział 2 lub 3 przy `KONIEC : 3`) [G 212–214, 220]; cykl `IDZ DO ROZDZIALU` 1→2→3→1 (nieskończony, bez wydruku) [G 216]; `BLOK (12 ◇ 2 + 7 + 2) : K` (w druku `◇` zamiast `◊` [?]) [G 217].
