# SB-podprogramy

źródło: SB 29, 72–73
wynik: w tekście
porównanie: ścisłe

Definicje podprogramów z SB. Źródło nie podaje wydruków.

## Kod 1
```
PODPROGRAM : DLUGOSC (X,Y,U,V)
DLUGOSC () = PWK ((X-U)*2 + (Y-X)* 2)
WROC
```

**Literówka druku** `(Y-X)` zamiast `(Y-V)` [SB 29]; zachowana jak w druku.

## Kod 2
```
PODPROGRAM:(U,V)=TRANS(X,Y,ALFA)
U=X◊COS(ALFA) + Y◊SIN(ALFA)
V=Y◊COS(ALFA) - X◊SIN(ALFA)
WROC
```

Podprogram o wielu wynikach [SB 72].

## Kod 3
```
PODPROGRAM:(*R)=SU(*X, *Y,N)
CALKOWITE:N,I
STRUKTURA(N):R,X,Y
*)R(I)=X(I)+Y(I)
POWTORZ:I=0(1)N
WROC
```

Wynik blokowy [SB 73].

## Uwagi
- Pominięto definicję `SH` (`PODPROGRAM : SH(X)` itd.): pełna w `programy/sb-024-sinus-hiperboliczny`. Poprawny wariant `DLUGOSC` (z brakiem zamykającego nawiasu) jest w `programy/sb-029-obwod-trojkata` [SB 30].
- Pominięto wywołania i `PODSTAW` (`(R,S)=TRANS(P,Q,BETA)`, `(*T)=SU(*U,*V,1+1)`, `(*T)=SU(*U,*V,2.0)` błędne, `PODSTAW:SU(*U,.,2)` itd.) [SB 73–77]: wymagają definicji i deklaracji niepodanych w tych samych fragmentach. W `BLOK(2):U,V,W,Z,T` / `(*T)=SU(*U, *V,2)` / `(*R)=SU(*T, *W,2)` **[?]** wynik zapisano do bloku `R`, ale zarezerwowano `Z` (niespójność druku) [SB 74]. W `PODSTAW:SU(*U:*V,2)` dwukropek między `*U` i `*V` prawdopodobnie literówka [SB 76].
- Nazwa podprogramu: pierwsze 3 znaki muszą się różnić od nazw funkcji (SIN, COS, TG, ASN, ACS, ATG, PWK, PWS, LN, EXP, ABS, ENT, DIV, MOD, SUM, ILN, DOL, ODL, SEL, MAX): `SINH` błędne, `SH` poprawne [SB 25–26]. Przypis ma `SEL` słabo czytelne (może `SIL`), `ASN` ucięte [?].
