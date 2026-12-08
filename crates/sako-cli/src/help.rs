//! Pomoc wiersza poleceń: `--pomoc [TEMAT]` (po polsku), `--help` (to samo po angielsku),
//! `--wersja` (docs/interpreter.md §4.5). Tekst jest podzielony na sekcje-tematy.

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
        aliases: &["uruchamianie", "start", "uzycie"],
        pl: "Uruchamianie
  sako [opcje] program.sako

  Program jest kompilowany do kodu maszynowego ZAM-41 i wykonywany na emulatorze.
  Wynik idzie na standardowe wyjście, komunikaty o błędach na standardowe wyjście
  błędów. Kod wyjścia: 0 = program zakończony, 1 = błąd programu (składnia, translacja,
  wykonanie, limit), 2 = błąd wywołania lub pliku, 3 = program używa czegoś, czego
  kompilator lub interpreter nie obsługuje.
  Opcje: --pomoc [TEMAT] (ta pomoc), --help (help in English), --wersja (numer wersji).

  Przykład:
    sako obliczenia.sako",
        en: "Running
  sako [options] program.sako

  The program is compiled to ZAM-41 machine code and run on the emulator. Program output
  goes to stdout, error messages to stderr. Exit code: 0 = program finished, 1 = program
  error (syntax, translation, runtime, limit), 2 = usage or file error, 3 = the program
  uses something the compiler or interpreter does not support.
  Options: --pomoc [TOPIC] (Polish help), --help (this help), --wersja (version number).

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
      --postmortem    po zakończeniu wypisz wartości zmiennych programu głównego
                      (bloki do 15 elementów)

  Przykład:
    sako -d arkusz.txt --postmortem obliczenia.sako",
        en: "Data and output
  -d, --dane FILE     data for CZYTAJ; without it, data is read from stdin
                      (a program with its own data after a DANE line reads only that)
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
                        Plik jest blokowany na czas działania (zob. --pomoc limity: --czekaj).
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
                        The file is locked while the program runs (see --pomoc limity: --czekaj).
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
  Opcję można powtarzać (po jednej na stację). Istniejące pliki są wczytywane na starcie
  (brak = pusta szpula), założona jest szpula 0; ZMIEN przełącza kolejno 0, 1, ... N, 0.
  Zapis tylko zmienionych szpul. Odpowiednik w sako.ini: tasma_a ... tasma_h.

  Przykład:
    sako -t A:1:tasma_a.bin -t B:dane_b.bin program.sako",
        en: "Tapes
  -t, --tasma S:FILE      tape station S (A-H or 0-7), a single reel in FILE
  -t, --tasma S:N:FILE    set of reels 0..N (N from 0 to 99) in files FILE with the number
                          before the last extension: A:3:tape.bin = tape.0.bin ... tape.3.bin
  The option may be repeated (one per station). Existing files are loaded at start (missing =
  empty reel), reel 0 is mounted; ZMIEN switches 0, 1, ... N, 0. Only changed reels are
  written. sako.ini equivalent: tasma_a ... tasma_h.

  Example:
    sako -t A:1:tape_a.bin -t B:data_b.bin program.sako",
    },
    Section {
        name: "limity",
        aliases: &["limity", "limit", "--limit", "--czekaj", "czekaj"],
        pl: "Limity
  --limit S:N    limit czasu w sekundach (ułamki dozwolone, S:0.5); domyślnie S:60
  --limit K:N    limit kroków (przyrostki k = 1000, M = 1 000 000, np. K:20k);
                 domyślnie bez limitu; przy kompilacji krokiem jest rozkaz emulatora
  Opcję można podać dwa razy (czas i kroki); kończy ten limit, który padnie pierwszy.
  0 = bez tego limitu. Goła liczba (--limit 5) jest błędem. Czas nie obejmuje czekania
  na wejście ani na blokady plików. Przekroczenie: błąd wykonania, kod 1.
  --czekaj S     czekaj najwyżej S sekund na plik bębna lub szpuli zajęty przez inny
                 proces (ułamki dozwolone, 0 = nie czekaj; domyślnie bez limitu)

  Przykład:
    sako --limit S:2 --limit K:20k --czekaj 5 program.sako",
        en: "Limits
  --limit S:N    time limit in seconds (fractions allowed, S:0.5); default S:60
  --limit K:N    step limit (suffixes k = 1000, M = 1,000,000, e.g. K:20k);
                 default none; when compiled, a step is one emulator instruction
  The option may be given twice (time and steps); whichever is hit first ends the run.
  0 = no such limit. A bare number (--limit 5) is an error. The time does not include
  waiting for input or for file locks. Exceeding a limit is a runtime error, exit code 1.
  --czekaj S     wait at most S seconds for a drum or reel file held by another process
                 (fractions allowed, 0 = do not wait; default: wait forever)

  Example:
    sako --limit S:2 --limit K:20k --czekaj 5 program.sako",
    },
    Section {
        name: "zbuduj",
        aliases: &["zbuduj", "-z", "--zbuduj", "plik", "exe"],
        pl: "Plik wykonywalny (-z)
  -z, --zbuduj PLIK   zamiast uruchamiać program, zbuduj samodzielny plik wykonywalny
                      (kopia sako z dopisanym kodem maszynowym ZAM-41; z --interpretuj:
                      z dopisanym tekstem programu)
  Do pliku trafiają: program, zawartość pliku -d, klucze, postmortem, czekaj, limit oraz
  bęben i taśmy jako ustawienia domyślne (rozmiar, ścieżki), z sako.ini/-m i z opcji.
  Uruchomiony plik zachowuje się jak `sako program.sako` i przyjmuje -d, -b, -t,
  --czekaj, --limit, --postmortem, które nadpisują wbudowane wartości.

  Przykład:
    sako -z obliczenia -d dane.txt obliczenia.sako
    ./obliczenia",
        en: "Executable file (-z)
  -z, --zbuduj FILE   instead of running the program, build a standalone executable
                      (a copy of sako with ZAM-41 machine code appended; with --interpretuj:
                      with the program text appended)
  The file embeds: the program, contents of the -d file, keys, postmortem, wait, limit,
  and the drum and tapes as defaults (size, paths), from sako.ini/-m and from options.
  The built file behaves like `sako program.sako` and accepts -d, -b, -t, --czekaj,
  --limit, --postmortem, which override the embedded values.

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
            "--sas",
            "sas",
        ],
        pl: "Tryby: kompilacja, --interpretuj, --sas
  (domyślnie)        kompilacja: program jest tłumaczony na kod maszynowy ZAM-41 i
                     wykonywany na emulatorze procesora. Obraz musi się zmieścić w pamięci
                     adresowalnej 32768 słów; inaczej kompilator odmawia (kod 3).
  -k, --kompiluj     przestarzałe, eksperymentalne: przyjmowane, bez skutku (kompilacja jest
                     domyślna)
      --interpretuj  eksperymentalne: wykonanie interpreterem zamiast kompilatora (nie ma
                     limitu rozmiaru; z -z buduje plik z tekstem programu)
      --sas PLIK     zapisz listing SAS skompilowanego programu (wymusza kompilację,
                     z --interpretuj to błąd wywołania)

  Przykład:
    sako --sas listing.sas program.sako
    sako --interpretuj duzy_program.sako",
        en: "Modes: compilation, --interpretuj, --sas
  (default)          compilation: the program is translated to ZAM-41 machine code and run
                     on the processor emulator. The image must fit in the addressable memory
                     of 32768 words; otherwise the compiler refuses (exit code 3).
  -k, --kompiluj     deprecated, experimental: accepted, no effect (compilation is the default)
      --interpretuj  experimental: run with the interpreter instead of the compiler (no size
                     limit; with -z builds a file carrying the program text)
      --sas FILE     write the SAS listing of the compiled program (forces compilation;
                     an error together with --interpretuj)

  Example:
    sako --sas listing.sas program.sako
    sako --interpretuj big_program.sako",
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
  spacji; BOM ignorowany; nagłówki [sekcja] pomijane; nieznany klucz daje ostrzeżenie.
  Opcje wiersza poleceń mają pierwszeństwo przed plikiem, a czołówka programu (KLUCZE)
  przed obiema.
  Klucze:
    beben = 40k            jak -b (N, N:PLIK, R:M albo R:M:PLIK)
    tasma_a ... tasma_h    jak -t dla stacji A-H (wartość N:PLIK albo PLIK)
    czekaj = 5             jak --czekaj (sekundy)
    limit = S:2,K:20k      jak --limit (kilka wartości po przecinku)
    postmortem = tak       jak --postmortem (tak/1/true/yes/on, nie/0/false/no/off)
    klucze = 1,5,7         włączone klucze pulpitu (0-23) dla GDY KLUCZ

  Przykład (zawartość sako.ini):
    beben = 2k:beben.bin
    limit = S:10",
        en: "File sako.ini
  -m, --maszyna FILE  machine configuration file. Without it, sako.ini in the current
                      directory is used if it exists (it is not searched for elsewhere).
  Format: lines `key = value`; comments start with ; or # at line start or after a space;
  BOM ignored; [section] headers skipped; an unknown key gives a warning.
  Command-line options override the file, and the program header (KLUCZE) overrides both.
  Keys:
    beben = 40k            like -b (N, N:FILE, R:M or R:M:FILE)
    tasma_a ... tasma_h    like -t for stations A-H (value N:FILE or FILE)
    czekaj = 5             like --czekaj (seconds)
    limit = S:2,K:20k      like --limit (several values separated by commas)
    postmortem = tak       like --postmortem (tak/1/true/yes/on, nie/0/false/no/off)
    klucze = 1,5,7         enabled console keys (0-23) for GDY KLUCZ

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

/// Cała pomoc: wstęp i wszystkie sekcje.
pub fn full(english: bool) -> String {
    let mut out = String::from(if english {
        "sako: SAKO compiler/interpreter (ZAM-41). Usage: sako [options] program.sako\n\
         Topics: --pomoc TOPIC prints a single section (in Polish).\n"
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
pub fn topics() -> String {
    let names: Vec<&str> = SECTIONS.iter().map(|s| s.name).collect();
    format!(
        "Tematy: {}. Można też podać opcję, np. --pomoc -t.\n",
        names.join(", ")
    )
}

/// Tekst `--pomoc [TEMAT]` i czy temat był znany.
pub fn polish(topic: Option<&str>) -> (String, bool) {
    match topic {
        None => (full(false), true),
        Some(t) => match find(t) {
            Some(s) => (format!("{}\n", s.pl), true),
            None => (format!("sako: nieznany temat „{t}”\n{}", topics()), false),
        },
    }
}

/// Krótka informacja bez argumentów i przy błędzie wywołania.
pub const SHORT: &str =
    "użycie: sako [opcje] program.sako\nPomoc: sako --pomoc\nHelp in English: sako --help";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topics_resolve_by_name_and_option() {
        for t in ["tasmy", "taśmy", "-t", "--tasma", "TASMY"] {
            assert_eq!(find(t).unwrap().name, "tasmy", "{t}");
        }
        assert_eq!(find("ini").unwrap().name, "ini");
        assert_eq!(find("--sas").unwrap().name, "tryby");
        assert!(find("xyz").is_none());
    }
}
