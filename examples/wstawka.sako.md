# Wstawka SAS: suma bloku i dodawanie ułamkowe

źródło: przykład własny
wynik: obliczony
porównanie: ścisłe

Zdanie `JEZYK SAS` z kodem maszynowym ZAM-41 między zdaniami SAKO: pętla `DOA A +` z `SOB` sumuje blok całkowity (nazwa bloku z listy to adres jego elementu zerowego), `UAD`, `DOZ`, `PAD` dodają dwie liczby ułamkowe. Wynik wraca do zmiennych SAKO.

## Kod
```
K) suma kwadratow 0..4 we wstawce SAS
CALKOWITE : N,S,A,I
BLOK (4) : A
N = 4
*) A (I) = I ◊ I
POWTORZ : I = 0(1)N
X = 1.5
Y = 2.25
S = 0
JEZYK SAS : A,N,S,X,Y,R
  UMB N
  UMA S
PETL) DOA A +
  SOB PETL
  PZA S
  UAD X
  DOZ Y
  PAD R
JEZYK SAKO
TEKST :
SUMA
DRUKUJ (3) : S
LINIA
TEKST :
X+Y
DRUKUJ (1,3) : R
LINIA
STOP NASTEPNY
KONIEC
```

## Wynik
```
SUMA  30
X+Y+3.750
|
```
