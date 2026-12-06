# G-deklaracje

źródło: G 65–82
wynik: w tekście
porównanie: ścisłe

`CALKOWITE`, `BLOK`, `STRUKTURA`, `TABLICA` z G. Przypadki 1–8 są poprawne (tylko tłumaczenie), 9–14 błędne.

## Kod 1
```
CALKOWITE : A1,A2,A3, -
B1,K,L, -
Z
```

Lista z przeniesieniem znakiem `-` [G 65].

## Kod 2
```
BLOK(7+2,2): K
```

Zakresy 9 i 2, 10×3 = 30 elementów, 60 miejsc [G 67].

## Kod 3
```
CALKOWITE : I,J
BLOK (2) : M,N,I
BLOK (3) : J,K
BLOK (1,2) : L
```

Kolejność rezerwacji pamięci: L, K, J, I, N, M; `L (2,2)` ma tę samą wartość co `K (2)`; `L (1,3)` to `K (0)` [G 69–70].

## Kod 4
```
BLOK (99) : A
A (99) = 199
STRUKTURA (9,9) : A
Z = A (9,9)
```

Z = 199 (ostatni element pola A) [G 81].

## Kod 5
```
CALKOWITE : I, J
BLOK (49) : A
I = 3
J = 4
STRUKTURA (I-1,J) : A
```

Pole 2×3×5 = 30 miejsc [G 81].

## Kod 6
```
TABLICA 1,2 : A
3.7 + 4.2 -3.2
A (1,0) = 3.5
A (1,1) : 14
A (1,2) = -12
*
```

Komentarz `3.7 + 4.2 -3.2` pomijany; `14` ≡ `14.`, `-12` ≡ `-12.`. W druku `TABLICA 1,2` bez nawiasów [G 74].

## Kod 7
```
TABLICA OKTALNA (2) : A
A (0) = 77.77.77.00.12.34.56.70
A (1) = 77.77.77.00.1
A (2) = 77.00.77
*
```

A(1) ≡ `0000000.77.77.77.00.1` [sic: w druku `0000000`], A(2) ≡ `00.77.00.77.0000.0000` [G 77].

## Kod 8
```
CALKOWITE : C
TABLICA OKTALNA (1,2) : C
1 2 3
4 5 66
*
1) A = C (1,2) + 10
```

Oktalne 66 = dziesiętnie 6×8+6 = 54, `C (1,2)` ma wartość 54; wartość A nie podana literalnie [G 77].

## Kod 9
```
CALKOWITE : A (7)
```

## Błąd 9
```
zmiennej indeksowanej nie wolno deklarować
```

## Kod 10
```
Z = 5
CALKOWITE : Z,M
M = Z + 2
```

## Błąd 10
```
Z użyte wcześniej jako ułamkowe, potem jako całkowite: brak zamiany typów
```

## Kod 11
```
BLOK (I,6, 0.3) : C
```

## Błąd 11
```
zakres zmienną / ułamkowy
```

## Kod 12
```
BLOK (-7) : B
```

## Błąd 12
```
zakres ujemny
```

## Kod 13
```
BLOK (4) : * ALA
```

## Błąd 13
```
gwiazdka w deklaracji bloku
```

## Kod 14
```
A = 7.7
BLOK (3) : A
```

## Błąd 14
```
blok po użyciu zmiennej o tej nazwie
```

## Uwagi
- Pominięto (kontekst nie do odtworzenia z samego fragmentu): `J (0) = 5` / `J (1) = 2` / `K (4) = 12.1` (`K (4)` niszczy J(0), J(1)) [G 70]; `STRUKTURA (2,3,1) : A` / `A (1,1,1) = (1 ◊ 4 + 1) ◊ 2 + 1` (pole 3×4×2 = 24, bez `BLOK`) [G 81]; błędne `STRUKTURA (Z) : A`, przekroczenie pola, `STRUKTURA` przed `BLOK` [G 82]; `CALKOWITE : A` / `BLOK (0) : A` z przenoszeniem [G 217, zob. `podprogramy/g-rozdzialy`].
- Przypadek 7: A(1) w druku `0000000...` [sic] [G 77].
