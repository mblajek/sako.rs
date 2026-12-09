# Wzorce kompilatora

Pliki `<nazwa przypadku>.out`: wynik kompilatora (wydruk, zakończenie, błędy miękkie, bęben)
dla każdego przypadku z `compile_diff`. Sprawdza je `tests/compile_golden.rs` (tylko kompilator).
Odświeżanie: `SAKO_BLESS=1 cargo test -p sako --test compile_golden` (w `cbox`: `cbox rust env SAKO_BLESS=1 cargo test ...`).

Wzorzec powstał z kompilatora tam, gdzie zgadzał się z interpreterem (klasa ZGODNE).
Wyjątek:

- `tests/compile/k4_sas_sin.sako#1.out`: wzorzec z kompilatora, nie z interpretera. Program
  (przykład G 356) wypisuje adres `E'` funkcji SIN; kompilat daje prawdziwy adres zastępczego
  słowa w obrazie, interpreter adres z własnej tablicy (do K4: E'/E" z prawdziwymi adresami).
  Zmiana długości kodu zmienia ten wzorzec.
