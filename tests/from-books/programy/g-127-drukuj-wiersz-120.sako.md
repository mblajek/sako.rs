# G-127-drukuj-wiersz-120

źródło: G [127]
wynik: w tekście

`BLOK (120)`, przypisanie wielokrotne `A (=I)= 48`, `A (120) = 58` (NL), `DRUKUJ WIERSZ`

## Kod
```
CALKOWITE: A,I
BLOK (120) : A
   LINIA
A (=I)= 48
A (120) = 58
DRUKUJ WIERSZ : A
STOP NASTEPNY
KONIEC
```

## Wynik
```
|
111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111111
```

## Uwagi
Źródło opisuje „ciąg 120 cyfr 1 oraz NL”; `.wynik` nie pochodzi ze źródła dosłownie, lecz z opisu (stąd nieco niepewne: NL od `LINIA` na początku). `A (=I)` — wielokrotne przypisanie `A(I)=48` dla I w dół do 0 [G 99–100]
