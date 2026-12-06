# SB-024-sinus-hiperboliczny

źródło: SB [24–25]
wynik: brak

definiowana funkcja `SH(X)`, `PODPROGRAM`, `WROC`, `NAME()=…`, zmienne lokalne

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

X = 0.2
FI = 1.5
Y = SIN(X - FI)◊SH(X - FI)+COS(2◊X)◊(SH(2xFI))*2
DRUKUJ (3.7) : Y
STOP NASTEPNY
PODPROGRAM : SH(X)
A = EXP(X)
B = EXP(-X)
SH() = (A - B) / 2
WROC
KONIEC:O
```

## Uwagi
Linia `Y=` zawiera `2xFI` (litera `x` zamiast `◊`) i `(SH(2xFI))*2` — literówka druku zachowana (**oczekiwany błąd translacji**; kod nie podany). Skan obcina początki wierszy [?]. Dwa bloki (PDF 24, 25)
