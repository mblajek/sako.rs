# SB-027-funkcje-hiperboliczne

źródło: SB [27–28]
wynik: brak

kilka podprogramów, wywołanie funkcji z funkcji (`TH` używa `SH`,`CH`)

## Kod
```
WYJSCIE:O=PDW(DW,DDW1) ;
PROBLEM:SAKO,PROGRAM.
NIWELUJ NADMIARY:TAK
TRANSLACJA

X = 0.5

Y=SIN(X)◊SH(2◊X)+TG(X)◊TH(3◊X)+COS(X)◊CH(4◊X)
STOP NASTEPNY

PODPROGRAM : SH(X)
SH() = (EXP(X) - EXP(-X)) /2
WROC

PODPROGRAM : CH(X)
CH() = (EXP(X) + EXP(-X)) /2
WROC

PODPROGRAM : TH(X)
TH() = SH(X)/CH(X)
WROC
KONIEC:O
```

## Uwagi
Program w dwóch blokach (PDF 27–28). **Brak `DRUKUJ`** — program tylko liczy Y i zatrzymuje się
