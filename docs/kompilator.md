# Kompilator SAKO → ZAM-41: projekt (M9)

Stan: projekt, przed implementacją. Skróty linków jak w [interpreter.md](interpreter.md): `06`, `08`, `13`, `ARCH` = [zam-41/architektura.md](zam-41/architektura.md), `ROZK` = [zam-41/rozkazy.md](zam-41/rozkazy.md), `PO` = [pytania-otwarte](sako/pytania-otwarte.md).

## 1. Cel

`sako -k prog.sako` tłumaczy program SAKO na kod maszynowy ZAM-41 i wykonuje go na emulatorze procesora (`zam41/cpu.rs`). `--sas PLIK` zapisuje listing w języku SAS (do czytania i porównań). Później `-z` z `-k` zbuduje plik wykonywalny z emulatorem i obrazem pamięci (znacznik `SAKOEXE2`, §8.3 interpretera).

Interpreter zostaje **wzorcem**. Każdy program, który kompilator obsługuje, musi dać ten sam wydruk co interpreter. Różnica oznacza błąd kompilatora albo regułę, której interpreter nie modeluje jak maszyna. Ten drugi przypadek kończy się decyzją w PO i zmianą jednej ze stron.

## 2. Czego źródła nie mają, a co trzeba zastąpić

Kodu translatora SAKO ani biblioteki (SO-141, Część III „Biblioteka”) nie ma w korpusie. Znamy tylko:
- układ pamięci programu [06 §6.2; G 244–245; JL 32, 75];
- układ podprogramu i podstawianie argumentów [13 §5; G 354–356];
- rozkazy maszyny [ROZK];
- przyczyny zakończenia [ROZK §7.2].

Dlatego:

- **Arytmetyka, sterowanie, pamięć, podprogramy** są tłumaczone na prawdziwe rozkazy: `DOA`, `MNM`, `DOZ`, `SMA`, `SOB`, `SSL`/`WRO`, modyfikacja B i adresowanie pośrednie.
- **Usługi systemu wykonania** liczy gospodarz (Rust), a nie kod ZAM-41. Należą do nich `DRUKUJ` (formatowanie), `CZYTAJ`, `TEKST`, funkcje elementarne, konwersje dziesiętne, bęben, taśmy, `ZMIEN`, `POST MORTEM` i błędy wykonania. Wywołanie usługi wygląda jak wywołanie podprogramu bibliotecznego:

  ```
  SSL RT_n
  <słowa parametrów: adresy z bitami B/P>
  ```

  `RT_n` to słowo w obszarze biblioteki (w programie: „podprogramy dołączane na końcu rozdziału” [G 353]). Gospodarz przechwytuje LR = `RT_n`, czyta parametry spod ULR i wraca na pierwsze słowo za parametrami. Mechanizm jest ten sam co pułapki wstawek (`interp/sas.rs`) i makr (`interp/sas_macros.rs`). Usługi mogą później zostać zastąpione kodem SAS bez zmiany kodu wywołującego.

## 3. Układ pamięci

Jak w interpreterze (§3.7 [interpreter.md](interpreter.md)), bo to ta sama pamięć:

| Adresy | Zawartość |
|---|---|
| 0–855 | obszar SO: wektory 4/5, wejścia P06–P31, pułapki gospodarza; obszar biblioteki `RT_n` |
| od 856 | kod rozdziału: kolejne jednostki (program główny, podprogramy z ramkami [13 §5.1]), stałe, miejsca robocze |
| od góry pola w dół | zmienne proste, bloki, tablice (algorytm [06 §6.3]) |

Rozdział jest osobnym obrazem kodu ładowanym na to samo miejsce przy `IDZ DO ROZDZIALU` (regeneracja [G 215]). Pole bloków jest wspólne dla rozdziałów [G 216].

Zmienne proste mają w skompilowanym programie stałe adresy, więc wstawki SAS dostają je bez kopiowania. To ich naturalne środowisko [13 §1.4].

## 4. Tłumaczenie

- **Wyrażenia.** Na wejściu jest postać pośrednia interpretera (`interp/code.rs`, `Op`, RPN po stacji rozrządowej Dijkstry). Generator ma stos czasu kompilacji z operandami: stała, zmienna, wartość w AM, miejsce robocze. Kod powstaje dopiero przy działaniu. Całkowite są w A, ułamkowe w AM; pośrednie wyniki idą do miejsc roboczych jednostki.
- **Całkowite:**
  - `+`/`−`: `DOA`/`ODA`;
  - `×`: `MNM` (iloczyn 46-bitowy; wynik i nadmiar wg §6);
  - `/` i `MOD`: `DZD`;
  - nadmiar w rejestrze N, który jest wskaźnikiem SAKO (PO 10.6).
- **Ułamkowe:** `DOZ`/`ODZ`/`MNZ`/`DZZ`. To te same działania `Flt48`, więc wynik jest identyczny z interpreterem z konstrukcji. Konwersje całkowita ↔ ułamkowa: `NOR`/`WBM`/`OKZ` albo usługa gospodarza (do ustalenia testami).
- **Bloki:** indeks liczony do B, dostęp `UMA baza +`. Dla elementów ułamkowych `UAD baza +` z podwójnym B, bo maszyna ma podwójną modyfikację właśnie dla liczb dwusłowowych [ROZK §2]. `STRUKTURA`: wymiary w słowach pamięci.
- **Sterowanie:**
  - `SKOCZ DO`: `SKO`;
  - `GDY`: porównanie na `ODA`/`ODZ` i `SMA`/`SZA` albo `POB` (z regułami ±0);
  - `SKOCZ WEDLUG`: tablica skoków przez `SSE` albo modyfikację B;
  - `POWTORZ`: kod wg 05 §6, ze zmienną sterującą w pamięci.
- **Podprogramy:** ramka z G 354: `F'`, `SKO * + n`, po dwa słowa na parametr.
  - Wywołujący wpisuje argumenty do ramki i robi `SSL F'`; powrót to `WRO F'`.
  - Bloki przechodzą przez nazwę jako `SKO baza +`.
  - Wynik funkcji wraca w A albo A,M [G 356].
  - Funkcje formalne (`E'`, `E"`) dostają prawdziwe adresy, a nie zastępcze jak w interpreterze.
- **Wstawki SAS:** asembler wstawek (`sas/`) wkleja kod w miejscu zdania; nazwy z listy dostają prawdziwe adresy.

## 5. Testy

- **Różnicowe:** każdy program korpusu (`tests/from-books`), przykłady i programy z testów interpretera idą obiema drogami; wydruki muszą być równe. Miara postępu to liczba programów zgodnych / obsługiwanych / nieobsługiwanych przez kompilator.
- **Jednostkowe:** generator dla pojedynczych zdań (oczekiwany listing SAS dla prostych przypadków).

## 6. Decyzje do podjęcia przed implementacją

1. **Nadmiar całkowity (PO 1.2).** Interpreter zawija wynik dopełnieniowo do 24 bitów (`Wrap24`). Maszyna wg KO obcina moduł od strony najstarszych bitów i zostawia znak [ROZK §1.1, `DOA`]: 8 388 607 + 1 daje 0 (moduł 2^23 mod 2^23), a nie słowo `-0`/`-8 388 608` jak przy zawinięciu dopełnieniowym. PO 1.2 wskazywał KO jako źródło rozstrzygnięcia, więc decyzja powinna przejść na obcinanie modułu (nowy wariant polityki) [wniosek].
2. **Znak zera całkowitego.** Maszyna daje −0 wg reguł [ROZK §1.3]; interpreter normalizuje wyniki do +0. To wpływa najwyżej na wydruk `-0` i wymaga decyzji, jak `DRUKUJ` pokazuje −0 całkowite.
3. **Mnożenie całkowite:** który fragment iloczynu `MNM` jest wynikiem SAKO i kiedy jest nadmiar (naturalnie: M z modułem iloczynu mod 2^23, nadmiar gdy moduł A ≠ 0) [wniosek].

## 7. Etapy

| Etap | Zakres | Odbiór |
|---|---|---|
| K1 | szkielet: moduł `compile/`, generator do SAS-owej postaci symbolicznej, konsolidacja i obraz, usługi `RT_n`, `sako -k`, `--sas`; całkowite wyrażenia, przypisanie, `DRUKUJ` całkowite, `TEKST`, `LINIA`, `SPACJA`, `SKOCZ DO`, `GDY`, `STOP`, `KONIEC`; harness różnicowy | pierwsze programy korpusu zgodne |
| K2 | ułamkowe, konwersje, funkcje standardowe (usługi), `POWTORZ` z gwiazdkami, `GDY BYL NADMIAR`, `GDY KLUCZ` | większość programów bez bloków i podprogramów |
| K3 | bloki, `TABLICA`, `STRUKTURA`, `CZYTAJ`/`DRUKUJ` bloków, przypisanie wielokrotne | JL 2–8 |
| K4 | podprogramy, funkcje, funkcje formalne, `PODSTAW`, wstawki SAS bez kopiowania | JL 9–11, SB |
| K5 | rozdziały, bęben, taśmy, `CZYTAJ`, POST MORTEM, plik wykonywalny `-z -k` | cały korpus |
