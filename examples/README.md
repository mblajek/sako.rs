# Przykłady programów SAKO

Krótkie, działające programy napisane od zera (nie przepisy z podręczników). Każdy plik `*.sako.md` ma format testów z [tests/from-books](../tests/from-books/README.md): `## Kod`, `## Dane`, `## Wynik`. Test `crates/sako/tests/examples.rs` uruchamia je wszystkie i wymaga zgodności wydruku. Wprowadzenie do pisania programów: [docs/sako/00-przewodnik.md](../docs/sako/00-przewodnik.md).

| Plik | Pokazuje |
|---|---|
| [quicksort.sako.md](quicksort.sako.md) | stos zamiast rekurencji, czytanie bloku po jednej liczbie na wiersz |
| [plecak.sako.md](plecak.sako.md) | tablica dwuwymiarowa, zagnieżdżone `POWTORZ`, relacja `>=` przez `>` |
| [pierwsze.sako.md](pierwsze.sako.md) | blok całkowity, pętla na `GDY` i etykietach, formatowanie wydruku |
| [pierwiastki.sako.md](pierwiastki.sako.md) | pętla po liczbach ułamkowych, funkcje `PWK`, `SIN`, `DRUKUJ (m.n)` |
| [podprogram.sako.md](podprogram.sako.md) | formuła operacyjna z wynikiem całkowitym, układ z `PODPROGRAM` |
| [wstawka.sako.md](wstawka.sako.md) | wstawka `JEZYK SAS`: pętla `SOB` po bloku i dodawanie ułamkowe w asemblerze |

Uruchomienie ręczne: wydobądź kod i dane do jednego pliku (dane po wierszu `DANE`) i wywołaj `sako plik.sako`.
