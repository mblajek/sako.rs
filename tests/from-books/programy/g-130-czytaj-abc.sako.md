# G-130-czytaj-abc

źródło: G [130]
wynik: brak

`CZYTAJ: A,B,C`, `LINIA`, dane z komentarzami („słupek”), liczba całkowita wczytana do zmiennej ułamkowej

## Kod
```
LINIA
CZYTAJ: A,B,C
DRUKUJ  3,3  : A,B,C
STOP NASTEPNY
KONIEC
```

## Dane
```
DANE PROGRAMU:                to jest komentarz
   A = 1.7                    A = i C : też są komentarzami
   14
   C : -7.2E-4
```

## Uwagi
**[?]** `DRUKUJ  3,3  : A,B,C` w druku bez nawiasów (literówka? **możliwy błąd translacji**; kod nie podany). Dane: A=1.7, B=14 (całkowite do ułamkowej), C=-7.2E-4 (zapis `7.2E-4`); linia `C : -7.2E-4` używa `:` jako separatora komentarza
