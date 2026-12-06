# SAKO i ZAM-41: rekonstrukcja

SAKO (System Automatycznego KOdowania) to polski język programowania wysokiego poziomu z lat 1959–1972. Działał na maszynach XYZ, ZAM-2, ZAM-21 i ZAM-41 oraz na Mińsku-22. Ten katalog jest odtworzeniem języka i maszyny ZAM-41 ze źródeł historycznych. Ma służyć jako **specyfikacja do napisania interpretera** i ewentualnie emulatora.

- Źródła i sposób cytowania opisuje [zrodla.md](zrodla.md).
- Odsyłacze wskazują strony PDF skanów; wierne transkrypcje źródeł nie są publikowane (prawa autorskie).

## Konwencje

**Cytowanie.** Każda reguła ma odsyłacz do strony PDF źródła, np. `[G 61]` albo `[W2 101; C1 40]`.

**Dialekty.** Treść jest oznaczana dialektem, którego dotyczy:

- **ZAM-41**: dialekt z lat 1970–72. Słowo 24-bitowe, liczby ułamkowe zmiennoprzecinkowe. Źródła: G, JL, SB, KO.
- **ZAM-2**: dialekt pierwotny dla XYZ i ZAM-2. Słowo 36-bitowe, stały przecinek ze skalami. Źródła: W2, C1, FA, F2.
- **M22**: dialekt dla Mińska-22. Nie jest tu opisywany, bo wyraźnie odbiega od pozostałych. Krótkie wzmianki w rozdziałach 03–08 są tylko poglądowe.

Gdy dialektu nie zaznaczono, reguła obowiązuje we wszystkich. Wolno tak napisać tylko wtedy, gdy źródła obu głównych dialektów to potwierdzają.

**Pewność.** Każde stwierdzenie ma jedno z oznaczeń:

- **[pewne]**: zgodne co najmniej dwa niezależne źródła, albo jedno źródło mówi to wprost i jednoznacznie, a nic mu nie przeczy.
- **[jedno źródło]**: tylko jedno źródło, w dodatku pośrednio, np. z przykładu.
- **[wniosek]**: wywnioskowane, a nie zapisane w źródle. Uzasadnienie podaje się obok.
- **[sprzeczność]**: źródła się nie zgadzają. Podaje się obie wersje z odsyłaczami.

**Pisownia.** Słowa kluczowe zapisuje się tak jak w druku, np. `POWTORZ`, `GDY BYL NADMIAR`. Znaki operatorów też jak w druku, z opisem przy pierwszym użyciu: `×` lub `◊` to mnożenie, `*` to potęga, `]` to relacja „większe” w niektórych drukach.

**Implementacje nie są źródłem.** Współczesne implementacje nie są źródłem wiedzy. Porównanie z nimi to osobny rozdział, pisany na końcu.

## Spis treści

Pozycje oznaczone ✅ są napisane, pozostałe zaplanowane.

| Plik | Temat |
|---|---|
| [sako/00-przewodnik.md](00-przewodnik.md) ✅ | przewodnik programisty: minimalny program, ściąga składni, wzorce, błędy |
| [zrodla.md](zrodla.md) ✅ | źródła, identyfikatory, zakresy źródeł |
| [historia.md](historia.md) ✅ | historia SAKO i maszyn ZAM |
| [sako/01-przeglad.md](01-przeglad.md) ✅ | przegląd języka, struktura programu |
| [sako/02-leksyka-znaki-kody.md](02-leksyka-znaki-kody.md) ✅ | znaki, wiersze, komentarze, etykiety, kody KW6, Ferranti, dalekopis |
| [sako/03-liczby-i-arytmetyka.md](03-liczby-i-arytmetyka.md) ✅ | liczby i ich reprezentacja, zakresy, skale, ósemkowe, nadmiar, zaokrąglanie |
| [sako/04-wyrazenia.md](04-wyrazenia.md) ✅ | wyrażenia arytmetyczne i logiczne, priorytety, funkcje |
| [sako/05-zdania.md](05-zdania.md) ✅ | przypisanie, skoki, `GDY`, `SKOCZ WEDLUG`, `POWTORZ`, `STOP`, `KONIEC` |
| [sako/06-deklaracje-i-pamiec.md](06-deklaracje-i-pamiec.md) ✅ | `CALKOWITE`, `BLOK`, `TABLICA`, `STRUKTURA`, skale |
| [sako/07-wejscie-wyjscie.md](07-wejscie-wyjscie.md) ✅ | `DRUKUJ` i jego formaty, `CZYTAJ`, `TEKST`, `LINIA`, `SPACJA`, wiersze |
| [sako/08-podprogramy-i-rozdzialy.md](08-podprogramy-i-rozdzialy.md) ✅ | `PODPROGRAM`, `PODSTAW`, `WROC`, rozdziały |
| [sako/09-beben-tasmy.md](09-beben-tasmy.md) ✅ | pamięć bębnowa i taśmy magnetyczne |
| [sako/10-system-translator.md](10-system-translator.md) ✅ | czołówka, dyrektywy, `POST MORTEM`, komunikaty błędów |
| [sako/11-gramatyka.md](11-gramatyka.md) ✅ | formalna gramatyka (W2 rozdz. 7) i różnice ZAM-41 |
| [sako/12-dialekty.md](12-dialekty.md) ✅ | ZAM-2, ZAM-41 i Mińsk-22 (m.in. Dodatek C z G) |
| [sako/13-wstawki-sas.md](13-wstawki-sas.md) ✅ | wstawki w języku SAS |
| [zam-41/architektura.md](../zam-41/architektura.md), [zam-41/rozkazy.md](../zam-41/rozkazy.md) ✅ | architektura, format rozkazu, rozkazy, wywołania systemu (SDY), urządzenia |
| zam2-xyz.md | maszyny ZAM-2 i XYZ w zakresie potrzebnym do SAKO |
| [tests/from-books/](../../tests/from-books/README.md) ✅ | korpus programów ZAM-41 z oryginalnymi wydrukami, czyli przyszłe testy |
| [implementacje.md](../implementacje.md) ✅ | porównanie z kompilatorem Acrimorisa i interpreterem z netlify |
| [interpreter.md](../interpreter.md) ✅ | projekt interpretera |
| [pytania-otwarte.md](pytania-otwarte.md) ✅ | zbiorcza lista niewiadomych |
