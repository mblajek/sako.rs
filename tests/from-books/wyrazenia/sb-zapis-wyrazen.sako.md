# SB-zapis-wyrazen

źródło: SB 15–18
wynik: w tekście
porównanie: ścisłe

Zapis wyrażeń w SB. Źródło nie podaje wartości `Y`.

## Kod
```
Y= ((3◊0.5*2-4.27)◊0.127)◊(7+3.21)/(457*(-0.35))
```

Wersja z PDF 17. Na PDF 15 (pełny program `SB-015-wyrazenie-arytmetyczne`) druk ma `…/(457*-0.35))`, inną wersję z niezbilansowanymi nawiasami. Obie z druku, żadna nie poprawiona [SB 15, 17].

## Uwagi
- `DRUKUJ (5.2) : Y` rezerwuje 5+2 miejsc na cyfry, +1 na znak, +1 na kropkę = 9 miejsc wydruku [SB 18]; zob. `drukuj/sb-formaty`.
- Pominięto zapisy samych wyrażeń (nie są zdaniami, więc nie da się ich przetłumaczyć bez dopisywania kodu): poprawne `5 + (-7)`, `5 ◊ (-7)`, `(2 - 7) ◊ 5`, `2 * (-3)` i błędne (tabela „Źle / Dobrze”) `5 + -7`, `5 ◊ -7`, `(2 - 7) 5`, `2 * -3`: ujemny argument bez nawiasów, brak `◊` [SB 18].
- Pominięto błędne nazwy zmiennych (nie są zdaniami): `COS` (myli się z funkcją), `X)1` (niedozwolony znak), `X,,` (niedozwolone znaki), `2X` (zaczyna się od cyfry). Znaczą tylko pierwsze 4 znaki: `WARIACJA` i `WARIANCJA` to jedna zmienna [SB 22].
