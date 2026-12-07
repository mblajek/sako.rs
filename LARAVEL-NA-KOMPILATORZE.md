# Laravel SAKO na kompilatorze ZAM-41: co trzeba zmienić

Notatka robocza dla sesji, która rozwija `laravel.sako`. Jest tylko na tej gałęzi (`kompilator`) i zniknie przy porządkowaniu historii.

## Stan

Gałąź `kompilator` w sako.rs ma kompilator SAKO → kod maszynowy ZAM-41 (`sako -k`), wykonywany na emulatorze procesora. Projekt i stan opisuje `docs/kompilator.md` (§12–15).

- **Interpreter** (bez `-k`) działa z laravelem jak dotąd: `make test` daje 19 passed.
- **Kompilator** przechodzi wszystkie programy testowe repozytorium: 189 programów daje wydruk identyczny z interpreterem, 0 odmów.
- **Laravel** kompilator odrzuca, bo jedyny rozdział nie mieści się w pamięci maszyny (kontrola jest **per rozdział**: rozdziały nakładają się w pamięci, więc liczy się największy, nie suma):

| `build.sako` (jeden rozdział) | słów |
|---|---|
| kod | 167 482 |
| stałe i miejsca robocze | 939 |
| zmienne proste | 2 247 |
| bloki (program główny 4 457, podprogramy 68 205) | 72 662 |
| razem | 243 330 |
| `build-dev.sako` (z testami) | więcej (ok. 300 tys.) |
| **pamięć programu ZAM-41** (856 … 32 768; adres w rozkazie: 15 bitów) | **31 912** |

Realny ZAM-41 był ciaśniejszy [JL 32, 75; docs/sako/06 §6.2]. Pamięć operacyjna miała typowo 20 tys. słów, a programowi zostawał obszar 856–15872, czyli około 15 tys. słów. Bębny: 1–3 po 32 tys. albo 64 tys. słów, w zestawie z JL programista ma około 42 tys.

## Jak sprawdzać

```bash
git clone -b kompilator https://github.com/mblajek/sako.rs && cd sako.rs && cargo build --release
```

```bash
sako -k build.sako
```

Uruchamia program skompilowany. Gdy któryś rozdział się nie mieści, komunikat (błąd translacji 99) podaje podział dla **każdego** rozdziału: kod, stałe, miejsca robocze, zmienne, bloki, razem z dostępnych i `wolne`/`BRAK`.

```bash
sako -k --sas build.sas build.sako
```

Zapisuje listing w SAS z numerami wierszy źródła, podzielony na rozdziały (`===== rozdział n`), także dla zbyt dużego programu. Widać w nim, co zajmuje miejsce.

```bash
make -s test SAKO="sako -k"
```

Odbiór. Przyda się skrypt w rodzaju `exec sako -k "$@"`, bo Makefile woła `$(SAKO) -m … -z …`. `-z -k` buduje plik wykonywalny z gotowym obrazem pamięci (bez parsowania przy starcie).

Wynik ma być taki sam jak z interpretera, bo interpreter jest wzorcem. Różnica oznacza błąd kompilatora: zgłoś go z najkrótszym programem odtwarzającym.

## Co zmienić w programie

Laravel nie ma rozdziałów (207 podprogramów w jednym programie głównym). Każdy rozdział musi zmieścić się w pamięci osobno razem ze swoim kodem i blokami; rozdziały nakładają się (kod od 856 w górę, bloki od `PAO : n`, domyślnie 32 768, w dół), więc ich rozmiary się nie sumują.

1. **Podział na rozdziały** (`ROZDZIAL n`, `IDZ DO ROZDZIALU`, docs/sako/08 §6). Np. jądro HTTP i routing, zapytania do bazy, auth z haszowaniem, migracje, konsola, testy.
   - Podprogram jest dostępny tylko w rozdziale, w którym leży, więc wspólne narzędzia (JSON, tekst, bęben) trzeba albo powielić, albo tak pociąć przepływ, żeby rozdział miał wszystko, czego używa.
   - Między rozdziałami przechodzą tylko bloki programu głównego zadeklarowane identycznie i w tej samej kolejności na początku każdego rozdziału: rezerwowane „od tego samego miejsca pamięci” [G 216; 06 §6.5]. Zmienne proste nie przechodzą. Sposób z SB 82: `BLOK (0) : A, B, C`, albo bęben.
2. **Duże bloki na bęben.** Najwięksi zjadacze pamięci, w elementach (ułamkowe zajmują 2 słowa):
   - `BLOK (26999) : AR`, sam prawie 2× więcej niż cała pamięć programu;
   - kilka buforów `BLOK (4095) : B` w różnych podprogramach;
   - `BLOK (895) : PID, PRW, CV, CNT`, czyli 4 × 896;
   - `BLOK (2047) : B`, `BLOK (1535) : BY` (×2), `BLOK (511) : OB, PW, TB`.

   Bloki podprogramów są statyczne i się sumują: każdy podprogram ma własne miejsce przez cały czas działania. Pomaga przeniesienie dużych buforów na bęben i przetwarzanie kawałkami (tak jak wiersze bazy). Pomaga też jeden wspólny bufor roboczy rozdziału (blok programu głównego) zamiast osobnego w każdym podprogramie.
3. **Kod.** Część rozmiaru to nasza wina: rozdzielacz funkcji formalnych (~10,7 tys. słów) i powtarzane wywołania błędów (~20,7 tys. wywołań). To poprawimy po stronie sako.rs. Po stronie programu pomaga mniej miejsc, w których funkcja formalna jest wołana z wieloma kandydatami, np. tablice tras `( )=APT(GET, TSK(), TIX(), TOW(), 60)`: każde wywołanie przez `TSK()` generuje gałąź na każdą możliwą funkcję podstawioną.
4. **Bęben.**
   - Kod rozdziałów leżał na bębnie od końca pojemności [G 240; 09 §1], a dane programu od zera.
   - Nasz emulator nie trzyma jeszcze kodu rozdziałów na symulowanym bębnie, więc limit bębna dla kodu nie jest sprawdzany. Uczciwie byłoby założyć, że kod wszystkich rozdziałów razem z bazą (64 tys.) mieści się w 3 × 64 tys. = 192 tys. słów.

## Cel

| Poziom | Warunek |
|---|---|
| minimum (to egzekwuje `-k`, per rozdział) | 856 + kod + stałe + miejsca robocze + zmienne + bloki programu głównego + własne tablice i bloki rozdziału ≤ `PAO` z czołówki (`PAO : n`), domyślnie 32 768 |
| wierny typowej maszynie | każdy rozdział w obszarze 856–15872, czyli `PAO : 15872`: wtedy `-k` sprawdza też to; kod wszystkich rozdziałów + baza ≤ 192 tys. słów bębna (tego `-k` nie sprawdza) |

Po stronie sako.rs w planie są:
- mniejszy kod: wspólne podstawienie argumentów funkcji formalnych, wspólne wywołania błędów;
- ewentualnie kod rozdziałów na symulowanym bębnie z czasem dostępu;
- tryb z czasem maszynowym ZAM-41 (szacunek: hasz o koszcie 10 to około 5 minut na prawdziwej maszynie).

Najprawdopodobniej to najdłuższy program, jaki kiedykolwiek napisano na ZAM-41.
