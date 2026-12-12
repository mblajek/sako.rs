//! Pomoc wiersza poleceń: `--pomoc [TEMAT]` (po polsku), `--help [TOPIC]` (to samo po angielsku),
//! `--wersja` (docs/interpreter.md §4.5). Domyślnie jeden ekran; `--pomoc X` opisuje jeden temat,
//! `--pomoc --` (`--help --`) wypisuje wszystkie sekcje.

/// Sekcja pomocy: nazwa tematu, przyjmowane nazwy (opcje i warianty bez polskich znaków),
/// tekst polski i angielski.
pub struct Section {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub pl: &'static str,
    pub en: &'static str,
}

pub const SECTIONS: &[Section] = &[
    Section {
        name: "uruchamianie",
        aliases: &[
            "uruchamianie",
            "start",
            "uzycie",
            "pomoc",
            "--pomoc",
            "help",
            "--help",
            "wersja",
            "--wersja",
        ],
        pl: "Uruchamianie
  sako [opcje] program.sako

  Program jest kompilowany do kodu maszynowego ZAM-41 i wykonywany na emulatorze.
  Wynik idzie na standardowe wyjście, komunikaty o błędach na standardowe wyjście
  błędów. Kod wyjścia: 0 = program zakończony, 1 = błąd programu (składnia, translacja,
  wykonanie, limit), 2 = błąd wywołania lub pliku, 3 = program używa czegoś, czego
  kompilator lub interpreter nie obsługuje.
  Opcje: --pomoc [TEMAT|--] (pomoc), --help (help in English), --wersja (numer wersji).

  Przykład:
    sako obliczenia.sako",
        en: "Running
  sako [options] program.sako

  The program is compiled to ZAM-41 machine code and run on the emulator. Program output
  goes to stdout, error messages to stderr. Exit code: 0 = program finished, 1 = program
  error (syntax, translation, runtime, limit), 2 = usage or file error, 3 = the program
  uses something the compiler or interpreter does not support.
  Options: --help [TOPIC|--] (this help), --pomoc (Polish help), --wersja (version number).

  Example:
    sako calc.sako",
    },
    Section {
        name: "dane",
        aliases: &[
            "dane",
            "wydruk",
            "-d",
            "--dane",
            "--postmortem",
            "postmortem",
        ],
        pl: "Dane i wydruk
  -d, --dane PLIK     dane dla CZYTAJ; bez tej opcji dane idą ze standardowego wejścia
                      (program z własnymi danymi po wierszu DANE czyta tylko je)
                      Przy terminalu lub odczycie czekającym ≥200 ms każdy odczyt ze standardowego wejścia zeruje limity S i K (--pomoc limit).
      --postmortem    po zakończeniu wypisz wartości zmiennych programu głównego
                      (bloki do 15 elementów)

  Przykład:
    sako -d arkusz.txt --postmortem obliczenia.sako",
        en: "Data and output
  -d, --dane FILE     data for CZYTAJ; without it, data is read from stdin
                      (a program with its own data after a DANE line reads only that)
                      When stdin is a terminal or a read waited >=200 ms, every read from it resets the S and K limits (--help limit).
      --postmortem    after the run print the values of the main program's variables
                      (blocks up to 15 elements)

  Example:
    sako -d sheet.txt --postmortem calc.sako",
    },
    Section {
        name: "beben",
        aliases: &["beben", "bęben", "-b", "--beben"],
        pl: "Bęben
  -b, --beben N         bęben o pojemności N słów, tylko w pamięci (k = 1024; domyślnie 40k)
  -b, --beben N:PLIK    bęben trwały: na starcie wczytany z PLIKU, na końcu zapisany
                        (słowa 24-bitowe po 3 bajty, big-endian; brak pliku = bęben pusty).
                        Plik jest blokowany na czas działania (zob. --pomoc limit: C:).
  -b, --beben R:M[:PLIK]  bęben „rzeczywisty”: M to pojemność fizyczna bębnów (R:64k, R:2x32k,
                        R:3x64k albo liczba słów). Obszar danych = M - system (23 152 słowa) -
                        program wynikowy na bębnie (obrazy kodu wszystkich rozdziałów i
                        dane początkowe tablic); program jest do tego kompilowany (bez
                        wykonania), także z --interpretuj. Gdy dane <= 0 albo PLIK jest większy,
                        błąd z bilansem w jednym wierszu, np.:
                          bębny 3 × 64k = 196 608, system 23 152, kod 62 725, dane 110 731
                        Zapis poza obszarem danych to błąd wykonania, jak przy zwykłym N.

  Przykład:
    sako -b 2k:beben.bin program.sako
    sako -b R:3x64k:beben.bin program.sako",
        en: "Drum
  -b, --beben N         drum of N words, in memory only (k = 1024; default 40k)
  -b, --beben N:FILE    persistent drum: loaded from FILE at start, saved at the end
                        (24-bit words, 3 bytes each, big-endian; missing file = empty drum).
                        The file is locked while the program runs (see --help limit: C:).
  -b, --beben R:M[:FILE]  real drum: M is the physical drum capacity (R:64k, R:2x32k,
                        R:3x64k or a word count). Data area = M - system (23,152 words) -
                        compiled program on the drum (code images of all chapters plus
                        initial table data); the program is compiled for this (not run),
                        also with --interpretuj. If the data area is <= 0 or FILE is larger,
                        the error shows the balance on one line, e.g.:
                          bębny 3 × 64k = 196 608, system 23 152, kod 62 725, dane 110 731
                        A write outside the data area is a run-time error, as with plain N.

  Example:
    sako -b 2k:drum.bin program.sako
    sako -b R:3x64k:drum.bin program.sako",
    },
    Section {
        name: "tasmy",
        aliases: &["tasmy", "taśmy", "tasma", "-t", "--tasma"],
        pl: "Taśmy
  -t, --tasma S:PLIK      stacja taśmowa S (A-H albo 0-7), jedna szpula w PLIKU
  -t, --tasma S:N:PLIK    komplet szpul 0..N (N od 0 do 99) w plikach PLIK z numerem przed
                          ostatnim rozszerzeniem: A:3:tasma.bin = tasma.0.bin ... tasma.3.bin
  Kilka taśm po przecinku w jednej opcji: -t A:p.tape,B:2:q.tape (opcję można też powtarzać).
  Przecinek dzieli taśmy tylko przed nową stacją (`,B:`, `,3:`); w nazwie pliku może stać.
  Istniejące pliki są wczytywane na starcie
  (brak = pusta szpula), założona jest szpula 0; ZMIEN przełącza kolejno 0, 1, ... N, 0.
  Zapis tylko zmienionych szpul. Odpowiednik w sako.ini: tasma_a ... tasma_h.

  Przykład:
    sako -t A:1:tasma_a.bin,B:dane_b.bin program.sako",
        en: "Tapes
  -t, --tasma S:FILE      tape station S (A-H or 0-7), a single reel in FILE
  -t, --tasma S:N:FILE    set of reels 0..N (N from 0 to 99) in files FILE with the number
                          before the last extension: A:3:tape.bin = tape.0.bin ... tape.3.bin
  Several tapes separated by commas in one option: -t A:p.tape,B:2:q.tape (the option may also
  be repeated). A comma splits tapes only before a new station (,B: or ,3:); otherwise it belongs to the file name. Existing files are loaded at
  start (missing = empty reel), reel 0 is mounted; ZMIEN switches 0, 1, ... N, 0. Only changed
  reels are written. sako.ini equivalent: tasma_a ... tasma_h.

  Example:
    sako -t A:1:tape_a.bin,B:data_b.bin program.sako",
    },
    Section {
        name: "limity",
        aliases: &["limity", "limit", "--limit", "czekaj", "czekanie"],
        pl: "Limity
  --limit S:N,K:N,C:N   lista po przecinku (opcję można też powtarzać)
  S:N   limit czasu: liczba całkowita sekund (S:2) albo milisekund z przedrostkiem m (S:500m);
        ułamek (S:0.5) jest błędem; domyślnie S:60
  K:N   limit kroków (k = 1000, M = 1 000 000, np. K:20k); domyślnie bez limitu;
        przy kompilacji krokiem jest rozkaz emulatora
  C:N   najdłuższe czekanie na plik bębna lub szpuli zajęty przez inny proces (jak S:,
        np. C:5, C:200m); C:0 = nie czekaj; domyślnie czeka bez limitu
  0 = bez tego limitu. Goła liczba (--limit 5) jest błędem. Kończy ten limit z S i K, który
  padnie pierwszy; przekroczenie to błąd wykonania, kod 1. Czas nie obejmuje czekania na
  wejście ani na blokady plików.
  Interakcja: gdy standardowe wejście jest terminalem lub odczyt czekał ≥200 ms, np. ssh/socat (dane nie z -d ani z DANE), każdy
  odczyt zeruje liczniki kroków i czasu, więc S i K dotyczą odcinka między odczytami.
  Przy potoku lub pliku (np. CGI: ./program < plik) nie zeruje: limit chroni cały przebieg.
  W sako.ini: limit = S:2,K:20k,C:5.

  Przykład:
    sako --limit S:2,K:20k,C:500m program.sako",
        en: "Limits
  --limit S:N,K:N,C:N   comma-separated list (the option may also be repeated)
  S:N   time limit: whole seconds (S:2) or milliseconds with the suffix m (S:500m);
        a fraction (S:0.5) is an error; default S:60
  K:N   step limit (k = 1000, M = 1,000,000, e.g. K:20k); default none; when compiled,
        a step is one emulator instruction
  C:N   longest wait for a drum or reel file held by another process (like S:, e.g. C:5,
        C:200m); C:0 = do not wait; default: wait forever
  0 = no such limit. A bare number (--limit 5) is an error. Whichever of S and K is hit first
  ends the run; exceeding a limit is a runtime error, exit code 1. The time does not include
  waiting for input or for file locks.
  Interaction: when stdin is a terminal or a read waited >=200 ms, e.g. ssh/socat (data not from -d or DANE), every read resets the
  step and time counters, so S and K apply to the stretch between reads. With a pipe or
  a file (e.g. CGI: ./program < file) nothing is reset: the limit guards the whole run.
  In sako.ini: limit = S:2,K:20k,C:5.

  Example:
    sako --limit S:2,K:20k,C:500m program.sako",
    },
    Section {
        name: "zbuduj",
        aliases: &["zbuduj", "-z", "--zbuduj", "plik", "exe"],
        pl: "Plik wykonywalny (-z)
  -z, --zbuduj PLIK   zamiast uruchamiać program, zbuduj samodzielny plik wykonywalny
                      (kopia sako z dopisanym kodem maszynowym ZAM-41; z --interpretuj:
                      z dopisanym tekstem programu)
  Do pliku trafiają: program, zawartość pliku -d, klucze, postmortem, limity (S, K, C), tryb
  konsoli oraz bęben i taśmy jako ustawienia domyślne (rozmiar, ścieżki), z sako.ini/-m i z opcji.
  Rygor źródła jest sprawdzany przy budowaniu i nie jest zapisywany.
  Uruchomiony plik zachowuje się jak `sako program.sako` z wbudowaną konfiguracją
  i ignoruje argumenty wiersza poleceń.

  Przykład:
    sako -z obliczenia -d dane.txt obliczenia.sako
    ./obliczenia",
        en: "Executable file (-z)
  -z, --zbuduj FILE   instead of running the program, build a standalone executable
                      (a copy of sako with ZAM-41 machine code appended; with --interpretuj:
                      with the program text appended)
  The file embeds: the program, contents of the -d file, keys, postmortem, limits (S, K, C),
  console mode, and the drum and tapes as defaults (size, paths), from sako.ini/-m and from options.
  The source strictness is checked at build time and is not stored.
  The built file behaves like `sako program.sako` and with the embedded
  configuration and ignores command-line arguments.

  Example:
    sako -z calc -d data.txt calc.sako
    ./calc",
    },
    Section {
        name: "tryby",
        aliases: &[
            "tryby",
            "tryb",
            "kompilacja",
            "kompiluj",
            "-k",
            "--kompiluj",
            "--interpretuj",
            "interpretuj",
            "--do-sas",
            "do-sas",
            "sas",
        ],
        pl: "Tryby: kompilacja, --interpretuj, --do-sas
  (domyślnie)        kompilacja: program jest tłumaczony na kod maszynowy ZAM-41 i
                     wykonywany na emulatorze procesora. Obraz musi się zmieścić w pamięci
                     adresowalnej 32768 słów; inaczej kompilator odmawia (kod 3).
  -k, --kompiluj     przestarzałe, eksperymentalne: przyjmowane, bez skutku (kompilacja jest
                     domyślna)
      --interpretuj  eksperymentalne: wykonanie interpreterem zamiast kompilatora (nie ma
                     limitu rozmiaru; z -z buduje plik z tekstem programu)
      --do-sas PLIK  zapisz listing SAS skompilowanego programu (wymusza kompilację,
                     z --interpretuj to błąd wywołania)

  Przykład:
    sako --do-sas listing.sas program.sako
    sako --interpretuj duzy_program.sako",
        en: "Modes: compilation, --interpretuj, --do-sas
  (default)          compilation: the program is translated to ZAM-41 machine code and run
                     on the processor emulator. The image must fit in the addressable memory
                     of 32768 words; otherwise the compiler refuses (exit code 3).
  -k, --kompiluj     deprecated, experimental: accepted, no effect (compilation is the default)
      --interpretuj  experimental: run with the interpreter instead of the compiler (no size
                     limit; with -z builds a file carrying the program text)
      --do-sas FILE  write the SAS listing of the compiled program (forces compilation;
                     an error together with --interpretuj)

  Example:
    sako --do-sas listing.sas program.sako
    sako --interpretuj big_program.sako",
    },
    Section {
        name: "klucze",
        aliases: &["klucze", "--klucze"],
        pl: "Klucze stolika operatora (--klucze)
  --klucze LISTA      numery kluczy (0-23) ustawionych w stanie 1, po przecinku, np.
                      --klucze 1,5,7; to samo co klucze= w sako.ini (ta składnia i te
                      same błędy). Czyta je zdanie GDY KLUCZ. Ma pierwszeństwo przed
                      klucze= z pliku, a zdanie KLUCZE w czołówce programu przed obiema.
                      Jest wbudowywane w plik z -z.

  Przykład:
    sako --klucze 1,5,7 program.sako",
        en: "Operator console keys (--klucze)
  --klucze LIST       numbers (0-23) of the keys set to 1, comma-separated, e.g.
                      --klucze 1,5,7; same as klucze= in sako.ini (same syntax and
                      errors). Read by GDY KLUCZ. Overrides klucze= from the file; the
                      KLUCZE sentence in the program header overrides both.
                      Embedded in the file built with -z.

  Example:
    sako --klucze 1,5,7 program.sako",
    },
    Section {
        name: "konsola",
        aliases: &["konsola", "--konsola"],
        pl: "Konsola (--konsola)
  --konsola TRYB      urządzenie programu: wyjście na stdout oraz dane ze stdin i z pliku -d
                      (także dane z -d zapisane w pliku z -z). Nie dotyczy: danych po DANE
                      w programie (to źródło, pilnuje ich --rygor), taśm, bębna, konsoli
                      operatora ani komunikatów na stderr. Wartości, z wielkością liter:
                      KW6, Kw6, kW6, kw6; domyślnie Kw6. To samo co konsola= w sako.ini,
                      opcja ma pierwszeństwo. Jest wbudowywane w plik z -z.
  Pierwsza litera nazwy to wielkość liter na wyjściu (KW6, Kw6: wielkie; kW6, kw6: małe).
  Pisownia jednolita (KW6, kw6) przyjmuje na wejściu tylko litery tej wielkości, mieszana
  (Kw6, kW6) obie. Każdy znak wejścia musi mieć kod KW6 (◊ tak, × nie; tabulator i polskie
  litery nie). Naruszenie zatrzymuje program (kod 1) z nazwą pliku, wierszem i kolumną.

  Przykład:
    sako --konsola kw6 program.sako < dane.txt",
        en: "Console (--konsola)
  --konsola MODE      the program's device: output to stdout and data from stdin and from
                      the -d file (also -d data stored in a -z file). Does not apply to:
                      data after DANE in the program (that is source, --rygor checks it),
                      tapes, drum, the operator console or stderr messages. Values, case
                      sensitive: KW6, Kw6, kW6, kw6; default Kw6. Same as konsola= in
                      sako.ini, the option wins. Embedded in the file built with -z.
  The first letter of the name is the output letter case (KW6, Kw6: upper; kW6, kw6: lower).
  A uniform spelling (KW6, kw6) accepts only letters of that case on input, a mixed one
  (Kw6, kW6) both. Every input character must have a KW6 code (◊ yes, × no; tab and Polish
  letters no). A violation stops the program (exit code 1) with file, line and column.

  Example:
    sako --konsola kw6 program.sako < data.txt",
    },
    Section {
        name: "rygor",
        aliases: &["rygor", "--rygor"],
        pl: "Rygor źródła (--rygor)
  --rygor LISTA       cały plik źródłowy (także komentarze, TEKST, dane po DANE, wstawki SAS,
                      czołówka) musi być zapisany w KW6: każdy znak ma kod KW6 w jednej
                      pisowni (◊, nie ×; bez tabulatora), litery tylko wielkie (Z:KW6)
                      albo tylko małe (Z:kw6). Polskie litery trzeba pisać A◊. Domyślnie
                      Z:KW6 i nie można go wyłączyć. Składnia jak --limit: przełączniki
                      LITERA:WARTOŚĆ po przecinku; na razie tylko Z:. To samo co rygor= w
                      sako.ini, opcja ma pierwszeństwo.
  Naruszenie to błąd programu (kod 1) z wierszem i kolumną. Sprawdzane przed parsowaniem
  w każdym trybie (także -z, --do-sas, --sprawdz). Nie jest zapisywane w pliku z -z.

  Przykład:
    sako --rygor Z:kw6 program_malymi.sako",
        en: "Source strictness (--rygor)
  --rygor LIST        the whole source file (comments, TEKST, data after DANE, SAS inserts,
                      header too) must be written in KW6: every character has a KW6 code in
                      one spelling (◊, not ×; no tab), letters only upper case (Z:KW6) or
                      only lower case (Z:kw6). Polish letters must be written A◊. The
                      default is Z:KW6 and it cannot be turned off. Syntax like --limit:
                      LETTER:VALUE switches separated by commas; only Z: for now. Same as
                      rygor= in sako.ini, the option wins.
  A violation is a program error (exit code 1) with line and column. Checked before parsing
  in every mode (also -z, --do-sas, --sprawdz). Not stored in the file built with -z.

  Example:
    sako --rygor Z:kw6 lowercase_program.sako",
    },
    Section {
        name: "sprawdz",
        aliases: &["sprawdz", "sprawdź", "--sprawdz"],
        pl: "Sprawdzanie (--sprawdz)
  --sprawdz           kompiluje program (z rygorem) i kończy: bez wykonania, bez pliku
                      wyjściowego, bez czytania danych. Sukces: kod 0 i nic na stdout. Błędy
                      jak zwykle (składnia, rygor: 1; wywołanie: 2; nieobsługiwane: 3).
                      Z --interpretuj sprawdza to, co przyjąłby interpreter. Z -z albo
                      --do-sas to błąd wywołania.

  Przykład:
    sako --sprawdz program.sako && echo poprawny",
        en: "Checking (--sprawdz)
  --sprawdz           compiles the program (with --rygor) and exits: no run, no output
                      file, no data read. Success: exit code 0 and nothing on stdout. Errors
                      as usual (syntax, strictness: 1; usage: 2; unsupported: 3). With
                      --interpretuj it checks what the interpreter would accept. With -z or
                      --do-sas it is a usage error.

  Example:
    sako --sprawdz program.sako && echo ok",
    },
    Section {
        name: "ini",
        aliases: &[
            "ini",
            "sako.ini",
            "-m",
            "--maszyna",
            "maszyna",
            "konfiguracja",
        ],
        pl: "Plik sako.ini
  -m, --maszyna PLIK  plik konfiguracji maszyny. Bez tej opcji używany jest sako.ini z
                      bieżącego katalogu, jeśli istnieje (nie szuka się go gdzie indziej).
  Format: wiersze `klucz = wartość`; komentarz od ; lub # na początku wiersza albo po
  spacji; nagłówki [sekcja] pomijane; nieznany klucz daje ostrzeżenie.
  Opcje wiersza poleceń mają pierwszeństwo przed plikiem, a czołówka programu (KLUCZE)
  przed obiema.
  Klucze:
    beben = 40k            jak -b (N, N:PLIK, R:M albo R:M:PLIK)
    tasma_a ... tasma_h    jak -t dla stacji A-H (wartość N:PLIK albo PLIK)
    limit = S:2,K:20k,C:5  jak --limit (lista po przecinku)
    postmortem = tak       jak --postmortem (tylko tak albo nie)
    klucze = 1,5,7         włączone klucze pulpitu (0-23) dla GDY KLUCZ
    konsola = kw6          jak --konsola (KW6, Kw6, kW6, kw6)
    rygor = Z:kw6          jak --rygor (Z:KW6 albo Z:kw6)

  Przykład (zawartość sako.ini):
    beben = 2k:beben.bin
    limit = S:10",
        en: "File sako.ini
  -m, --maszyna FILE  machine configuration file. Without it, sako.ini in the current
                      directory is used if it exists (it is not searched for elsewhere).
  Format: lines `key = value`; comments start with ; or # at line start or after a space;
  [section] headers skipped; an unknown key gives a warning.
  Command-line options override the file, and the program header (KLUCZE) overrides both.
  Keys:
    beben = 40k            like -b (N, N:FILE, R:M or R:M:FILE)
    tasma_a ... tasma_h    like -t for stations A-H (value N:FILE or FILE)
    limit = S:2,K:20k,C:5  like --limit (comma-separated list)
    postmortem = tak       like --postmortem (only tak or nie)
    klucze = 1,5,7         enabled console keys (0-23) for GDY KLUCZ
    konsola = kw6          like --konsola (KW6, Kw6, kW6, kw6)
    rygor = Z:kw6          like --rygor (Z:KW6 or Z:kw6)

  Example (contents of sako.ini):
    beben = 2k:drum.bin
    limit = S:10",
    },
];

/// Wersja programu (pierwszy i jedyny wiersz `--wersja`).
pub fn version() -> String {
    format!("{}\n", sako::VERSION)
}

/// Zamienia polskie litery na ASCII i małe litery, żeby `taśmy` = `tasmy`.
fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

/// Sekcja o danej nazwie, nazwie opcji (`-t`, `--limit`) albo wariancie (`tasmy`, `taśmy`).
pub fn find(topic: &str) -> Option<&'static Section> {
    let t = fold(topic.trim());
    SECTIONS
        .iter()
        .find(|s| s.aliases.iter().any(|a| fold(a) == t))
}

/// Sekcja ekranu `--pomoc`: tytuł i pary (opcja, opis).
type Group = (&'static str, &'static [(&'static str, &'static str)]);

const GROUPS_PL: &[Group] = &[
    (
        "Pomoc",
        &[
            ("--pomoc", "ta pomoc"),
            (
                "--pomoc X",
                "więcej o argumencie X, np. --pomoc beben (albo --pomoc --beben)",
            ),
            ("--pomoc --", "pełna pomoc"),
            ("--help", "help in English"),
            ("--wersja", "numer wersji (w pierwszym wierszu)"),
        ],
    ),
    (
        "Dane i urządzenia",
        &[
            (
                "-d, --dane PLIK",
                "arkusz danych dla CZYTAJ (bez tej opcji: standardowe wejście)",
            ),
            (
                "-b, --beben N[:PLIK]",
                "bęben: N słów danych [z pliku]; R:3x64k = pojemność rzeczywista",
            ),
            (
                "-t, --tasma S[:N]:PLIK",
                "taśma S (A–H), [komplet szpul 0..N]; kilka: A:p.tape,B:2:q.tape",
            ),
            ("-m, --maszyna PLIK", "konfiguracja maszyny (sako.ini)"),
        ],
    ),
    (
        "Wykonanie",
        &[
            (
                "--limit S:N,K:N,C:N",
                "czas (S, np. 2 albo 500m), kroki (K, np. 20k), czekanie na pliki (C)",
            ),
            (
                "--klucze 1,5,7",
                "klucze stolika operatora w stanie 1 (GDY KLUCZ)",
            ),
            (
                "--konsola TRYB",
                "wejście i wyjście: KW6, Kw6, kW6, kw6; domyślnie Kw6 (--pomoc konsola)",
            ),
            (
                "--rygor Z:KW6|Z:kw6",
                "źródło tylko ze znaków KW6, domyślnie Z:KW6 (--pomoc rygor)",
            ),
            ("--postmortem", "wartości zmiennych po zakończeniu"),
            (
                "--interpretuj",
                "interpreter zamiast kompilacji (eksperymentalne)",
            ),
        ],
    ),
    (
        "Kompilacja",
        &[
            ("-z, --zbuduj PLIK", "plik wykonywalny z programem"),
            (
                "--sprawdz",
                "tylko sprawdź program (kompilacja i --rygor), bez wykonania",
            ),
            (
                "--do-sas PLIK",
                "zapisz listing SAS skompilowanego programu",
            ),
        ],
    ),
];

const GROUPS_EN: &[Group] = &[
    (
        "Help",
        &[
            ("--help", "this help"),
            (
                "--help X",
                "more about argument X, e.g. --help beben (or --help --beben)",
            ),
            ("--help --", "full help"),
            ("--pomoc", "pomoc po polsku (Polish help)"),
            ("--wersja", "version number (on the first line)"),
        ],
    ),
    (
        "Data and devices",
        &[
            (
                "-d, --dane FILE",
                "data sheet for CZYTAJ (without it: standard input)",
            ),
            (
                "-b, --beben N[:FILE]",
                "drum: N data words [from a file]; R:3x64k = real capacity",
            ),
            (
                "-t, --tasma S[:N]:FILE",
                "tape S (A-H), [set of reels 0..N]; several: A:p.tape,B:2:q.tape",
            ),
            ("-m, --maszyna FILE", "machine configuration (sako.ini)"),
        ],
    ),
    (
        "Execution",
        &[
            (
                "--limit S:N,K:N,C:N",
                "time (S, e.g. 2 or 500m), steps (K, e.g. 20k), file wait (C)",
            ),
            (
                "--klucze 1,5,7",
                "operator console keys set to 1 (GDY KLUCZ)",
            ),
            (
                "--konsola MODE",
                "input and output: KW6, Kw6, kW6, kw6; default Kw6 (--help konsola)",
            ),
            (
                "--rygor Z:KW6|Z:kw6",
                "source in KW6 characters only, default Z:KW6 (--help rygor)",
            ),
            ("--postmortem", "variable values after the run"),
            (
                "--interpretuj",
                "interpreter instead of compilation (experimental)",
            ),
        ],
    ),
    (
        "Compilation",
        &[
            ("-z, --zbuduj FILE", "executable file with the program"),
            (
                "--sprawdz",
                "only check the program (compilation and --rygor), no run",
            ),
            (
                "--do-sas FILE",
                "write the SAS listing of the compiled program",
            ),
        ],
    ),
];

/// Ekran `--pomoc` (przypomnienie): opisy w każdej sekcji zaczynają się w jednej kolumnie,
/// tuż za najdłuższą opcją tej sekcji (+ 2 spacje).
fn overview(english: bool) -> String {
    let mut out = String::from(if english {
        "sako [...] program.sako\nDefault: compile to ZAM-41 code and run on the emulator.\n"
    } else {
        "sako [...] program.sako\nDomyślnie: kompilacja do kodu ZAM-41 i wykonanie na emulatorze.\n"
    });
    for (title, rows) in if english { GROUPS_EN } else { GROUPS_PL } {
        let w = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
        out.push_str(&format!("\n{title}\n"));
        for (opt, desc) in *rows {
            out.push_str(&format!("  {opt:<w$}  {desc}\n"));
        }
    }
    out
}

/// Czy temat to prośba o pełną pomoc (`--`).
fn is_all(t: &str) -> bool {
    matches!(fold(t.trim()).as_str(), "--")
}

/// Cała pomoc: wstęp i wszystkie sekcje.
pub fn full(english: bool) -> String {
    let mut out = String::from(if english {
        "sako: SAKO compiler/interpreter (ZAM-41). Usage: sako [options] program.sako\n\
         One section: sako --help TOPIC (a section name or an option, e.g. --help -t).\n"
    } else {
        "sako: kompilator i interpreter języka SAKO (ZAM-41). Użycie: sako [opcje] program.sako\n\
         Jedna sekcja: sako --pomoc TEMAT (tematy: nazwa sekcji albo opcja, np. --pomoc -t).\n"
    });
    for s in SECTIONS {
        out.push('\n');
        out.push_str(if english { s.en } else { s.pl });
        out.push('\n');
    }
    out
}

/// Lista tematów (dla nieznanego tematu).
pub fn topics(english: bool) -> String {
    let names: Vec<&str> = SECTIONS.iter().map(|s| s.name).collect();
    if english {
        format!(
            "Topics: {}, -- (all). An option also works, e.g. --help -t.\n",
            names.join(", ")
        )
    } else {
        format!(
            "Tematy: {}, -- (wszystko). Można też podać opcję, np. --pomoc -t.\n",
            names.join(", ")
        )
    }
}

/// Tekst `--pomoc [TEMAT]` / `--help [TOPIC]` i czy temat był znany.
pub fn help(topic: Option<&str>, english: bool) -> (String, bool) {
    match topic {
        None => (overview(english), true),
        Some(t) if is_all(t) => (full(english), true),
        Some(t) => match find(t) {
            Some(s) => (format!("{}\n", if english { s.en } else { s.pl }), true),
            None if english => (
                format!("sako: unknown topic \"{t}\"\n{}", topics(true)),
                false,
            ),
            None => (
                format!("sako: nieznany temat „{t}”\n{}", topics(false)),
                false,
            ),
        },
    }
}

/// Bez argumentów i przy błędzie wywołania (nie zdradza języka).
pub const SHORT: &str = "sako [...] program.sako\n  --help   help\n  --pomoc  pomoc";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_resolve_by_name_and_option() {
        for t in ["tasmy", "taśmy", "-t", "--tasma", "TASMY"] {
            assert_eq!(find(t).unwrap().name, "tasmy", "{t}");
        }
        assert_eq!(find("ini").unwrap().name, "ini");
        assert_eq!(find("--do-sas").unwrap().name, "tryby");
        assert!(find("xyz").is_none());
    }

    #[test]
    fn overview_fits_one_screen() {
        for t in [overview(false), overview(true)] {
            assert!(t.lines().count() <= 30, "{}", t.lines().count());
        }
    }

    #[test]
    fn overview_columns_are_tight_per_section() {
        for en in [false, true] {
            for (title, rows) in if en { GROUPS_EN } else { GROUPS_PL } {
                let max = rows.iter().map(|r| r.0.chars().count()).max().unwrap();
                let text = overview(en);
                let body = text.split(&format!("\n{title}\n")).nth(1).unwrap();
                let mut tight = false;
                for l in body.lines().take_while(|l| l.starts_with("  ")) {
                    let rest = &l[2..];
                    let gap = rest.find("  ").unwrap();
                    let col = gap + (rest[gap..].len() - rest[gap..].trim_start().len());
                    assert_eq!(col, max + 2, "{title}: {l}");
                    tight |= gap == max;
                }
                assert!(tight, "{title}: najdłuższy wpis bez dokładnie 2 spacji");
            }
        }
    }
}
