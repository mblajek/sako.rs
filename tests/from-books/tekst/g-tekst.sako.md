# G-tekst

źródło: G 124–126
wynik: w tekście
porównanie: ścisłe

`TEKST` i `TEKST WIERSZY`.

## Kod 1
```
TEKST

MOWA
```

Pusty wiersz po `TEKST` jest tekstem do wypisania, a `MOWA` zostaje potraktowane jako błędne zdanie [G 124].

## Błąd 1
```
MOWA jest błędnym zdaniem
```

## Kod 2
```
LINIA
TEKST WIERSZY 5
1
2
3
4
5
```

Pięć wierszy (kolumna liczb) przepisanych na wyjście [G 125]. Źródło nie podaje wydruku literalnie.

## Uwagi
- Program `G-123-tekst-przyklad` jest w `programy/`; jego wydruk `123TO␣␣JEST␣␣TEKST␣1234` nie ma spacji znaku przed `123` wbrew regule (zob. `docs/sako/pytania-otwarte.md`) [G 124].
- Pominięto przykład `TEKST WIERSZY 4` z wierszami `WIERSZE PUSTE NALEŻY UWZGLEDNIC` (w druku komentarz „te dwa wiersze też są liczone”): pokazane tylko 2 wiersze niepuste i puste, mniej niż 4, więc kodu nie da się odtworzyć [G 126].
