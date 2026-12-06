# SB-015-wyrazenie-arytmetyczne

źródło: SB [15–17]
wynik: brak

czołówka, przypisanie wyrażenia z `◊`, `*` (potęga), `DRUKUJ (5.2)`, `STOP NASTEPNY`, `KONIEC:O`

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.

NIWELUJ NADMIARY:TAK
TRANSLACJA

Y= ((3◊0.5*2-4.27)◊0.127)◊(7+3.21)/(457*-0.35))
DRUKUJ (5.2):Y
STOP NASTEPNY
KONIEC:O
```

## Uwagi
Druk: `Y= ((3◊0.5*2-4.27)◊0.127)◊(7+3.21)/(457*-0.35))` — nawiasy niezbilansowane (**oczekiwany błąd translacji, kod nie podany**), a w PDF 17 ta sama linia jest poprawiona (`(457*(-0.35))`, w testy z SB w katalogach tematycznych (`tests/from-books/*/sb-*.sako.md`)). Odczyt niepewny `[?]`: „300.5” czytane jako `3◊0.5`. Wartość Y nie podana
