//! Drzewo składniowe SAKO (docs/interpreter.md §2.4; 04 §9.1; 11 §3.5).
//!
//! Wyrażenia są płaskimi listami RPN [`Expr`]; program to płaska lista zdań [`Labeled<Stmt>`]
//! (rozdziały i podprogramy jako zdania [`Stmt::Rozdzial`], [`Stmt::Podprogram`]; strukturę
//! jednostek buduje interpreter).
//! Zdania rozpoznane, lecz nieobsługiwane w M1, trafiają do [`Stmt::Unsupported`],
//! żeby dało się liczyć pokrycie.

use crate::lexer::{Keyword, NumKind, Token};
use crate::source::{HeaderSentence, Label, RawLine};
use std::fmt;

/// Klucz nazwy jako liczba: do 4 znaków KW6 po 6 bitów, pierwszy znak na najstarszych bitach
/// (bity 23..18), brakujące znaki to 0. Kody liter i cyfr są różne od 0, więc `A` ≠ `A0`.
/// Obliczany raz przy parsowaniu; zastępuje napisy jako klucze map interpretera.
///
/// Dwa wyjątki od KW6: (1) znak zastępczy 1..=26 z nazw „sprzed deklaracji”
/// ([`crate::versions::before_declaration`]) dostaje kod z nieużywanych w nazwach (1..=20 i
/// 58..=63), więc jest odwracalny i różny dla każdej litery; (2) znak spoza KW6 (lekser go nie
/// przepuszcza) dostaje kod 47 (nieistotny, nigdy nie występuje w nazwie): bez paniki i bez
/// kolizji z poprawną nazwą, ale tekst z [`NameKey::text`] jest wtedy przybliżony.
/// Bit 24 oznacza klucz funkcji (zob. [`NameKey::func`]), odróżniając `F()` od zmiennej `F`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NameKey(u32);

impl NameKey {
    const FUNC_BIT: u32 = 1 << 24;
    const UNKNOWN: u32 = 47;

    fn code_of(c: char) -> u32 {
        match c as u32 {
            b @ 1..=20 => b,
            b @ 21..=26 => b + 37,
            _ => crate::kw6::from_char(c).map_or(Self::UNKNOWN, u32::from),
        }
    }

    fn char_of(code: u32) -> char {
        match code {
            1..=20 => char::from(code as u8),
            58..=63 => char::from((code - 37) as u8),
            _ => crate::kw6::to_char(code as u8).unwrap_or('?'),
        }
    }

    /// Klucz z pierwszych 4 znaków tekstu (do 4 znaków znaczących, [G 32]).
    pub fn from_text(text: &str) -> NameKey {
        let mut chars = text.chars();
        let mut k = 0u32;
        for _ in 0..4 {
            k = (k << 6) | chars.next().map_or(0, Self::code_of);
        }
        NameKey(k)
    }

    /// Klucz funkcji (3 znaki): czwarty znak wyzerowany, bez znacznika funkcji.
    pub fn key3(self) -> NameKey {
        NameKey(self.0 & !0x3f)
    }

    /// Klucz funkcji w zbiorze deklaracji (`CALKOWITE : F()`): klucz 3-znakowy ze znacznikiem,
    /// różny od klucza zmiennej o tej samej nazwie.
    pub fn func(self) -> NameKey {
        NameKey((self.0 & !0x3f) | Self::FUNC_BIT)
    }

    /// Klucz nazwy „sprzed deklaracji” (`None`, gdy nazwa nie zaczyna się od litery);
    /// zgodny z [`crate::versions::before_declaration`].
    pub fn before_declaration(self) -> Option<NameKey> {
        let first = (self.0 >> 18) & 0x3f;
        let letter = (21..=46).contains(&first).then(|| first - 20)?;
        let marker = Self::code_of(char::from(letter as u8));
        Some(NameKey((self.0 & 0x3_ffff) | (marker << 18)))
    }

    /// Tekst klucza (do komunikatów i porządku alfabetycznego); dla klucza funkcji z `()`.
    pub fn text(self) -> String {
        let mut s = String::new();
        for i in (0..4).rev() {
            let code = (self.0 >> (6 * i)) & 0x3f;
            if code != 0 {
                s.push(Self::char_of(code));
            }
        }
        if self.0 & Self::FUNC_BIT != 0 {
            s.push_str("()");
        }
        s
    }
}

impl fmt::Display for NameKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text())
    }
}

/// Nazwa (zmienna, blok, funkcja) z pozycją w źródle. Tekst jest pełny i zawsze pisany wielkimi
/// literami (lekser składa litery przez KW6); klucz [`NameKey`] identyfikuje pierwsze 4 znaki
/// (zmienne, bloki) lub 3 (funkcje, [`Name::key3`]) — [G 32], 02 §10 pkt 7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub key: NameKey,
    pub line: u32,
    pub col: u32,
}

impl Name {
    pub fn new(text: String, line: u32, col: u32) -> Name {
        let key = NameKey::from_text(&text);
        Name {
            text,
            key,
            line,
            col,
        }
    }

    /// Klucz zmiennej lub bloku (4 znaki).
    pub fn key4(&self) -> NameKey {
        self.key
    }

    /// Klucz funkcji lub podprogramu (3 znaki).
    pub fn key3(&self) -> NameKey {
        self.key.key3()
    }

    /// Zmienia tekst nazwy i przelicza klucz.
    pub fn set_text(&mut self, text: String) {
        self.key = NameKey::from_text(&text);
        self.text = text;
    }

    /// Pierwsze 3 znaki tekstu: nazwa funkcji języka do porównań z napisami (`"SIN"`).
    pub fn fname(&self) -> &str {
        &self.text[..self.text.len().min(3)]
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&crate::versions::display_text(&self.text))
    }
}

/// Odwołanie do etykiety (`1A`, `2A7`, `77`); klucz to 4 pierwsze znaki.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelRef {
    pub text: String,
    pub id: NameKey,
    pub line: u32,
    pub col: u32,
}

impl LabelRef {
    pub fn new(text: String, line: u32, col: u32) -> LabelRef {
        let id = NameKey::from_text(&text);
        LabelRef {
            text,
            id,
            line,
            col,
        }
    }

    pub fn key(&self) -> &str {
        &self.text[..self.text.len().min(4)]
    }
}

/// Cel skoku: etykieta albo `NASTEPNY` [G 42].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Next,
    Label(LabelRef),
}

/// Stała liczbowa: surowy tekst (bez spacji, wielkie litery) i rodzaj.
/// W wyrażeniu dopuszczalne tylko [`NumKind::Int`] i [`NumKind::Fraction`] (04 §1.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Number {
    pub text: String,
    /// Wartość stałej całkowitej policzona raz przy parsowaniu (za długi zapis: `i64::MAX`,
    /// co i tak daje nadmiar); dla stałych innych rodzajów 0.
    pub int: i64,
    pub kind: NumKind,
    pub line: u32,
    pub col: u32,
}

/// Działanie dwuargumentowe (04 §2; ZAM-41: `*` > `◊` > `/` > `-` > `+`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    /// `◊` (także `×`, `◇`)
    Mul,
    Div,
    /// `*` (potęgowanie)
    Pow,
}

impl BinOp {
    /// Priorytet (większy wiąże mocniej); wszystkie działania są lewostronne [G 48–57].
    pub fn precedence(self) -> u8 {
        match self {
            BinOp::Add => 1,
            BinOp::Sub => 2,
            BinOp::Div => 3,
            BinOp::Mul => 4,
            BinOp::Pow => 5,
        }
    }

    pub fn symbol(self) -> char {
        match self {
            BinOp::Add => '+',
            BinOp::Sub => '-',
            BinOp::Mul => '◊',
            BinOp::Div => '/',
            BinOp::Pow => '*',
        }
    }
}

/// Rodzaj argumentu wywołania funkcji definiowanej (11 §3.3: `arg`).
/// Argument zwykły to wartość wyrażenia zdjęta ze stosu; pozostałe nie mają wartości.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArgSpec {
    /// Wyrażenie: jedna wartość na stosie RPN.
    Expr,
    /// `*A`: blok przez nazwę.
    Block(Name),
    /// `F()`: funkcja przez nazwę.
    Func(Name),
    /// `.`: pusty argument [G 180].
    Empty,
}

/// Element odwrotnej notacji polskiej (RPN). Operandy odkładają wartość na stos,
/// operatory zdejmują argumenty (docs/interpreter.md §2.4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Num(Number),
    /// Zmienna prosta (lub zerowy element bloku, 04 §3).
    Var(Name),
    /// `NAZWA(i1, …)` niebędące funkcją standardową: element bloku (albo wywołanie funkcji
    /// definiowanej, co rozstrzyga dopiero analiza). Zdejmuje `argc` indeksów.
    Index {
        name: Name,
        argc: usize,
    },
    /// Funkcja standardowa po nazwie (klucz 3 znaków, [`is_standard_function`]); zdejmuje `argc`.
    Call {
        func: Name,
        argc: usize,
    },
    /// Wywołanie funkcji definiowanej z argumentami specjalnymi (`*A`, `F()`, `.`) lub bez
    /// argumentów. Zdejmuje tyle wartości, ile jest [`ArgSpec::Expr`] na liście.
    UserCall {
        name: Name,
        args: Vec<ArgSpec>,
    },
    /// Znak jednoargumentowy obejmujący całe wyrażenie (ZAM-41, 04 §2.4a); pozycja znaku.
    Neg {
        line: u32,
        col: u32,
    },
    Pos {
        line: u32,
        col: u32,
    },
    /// Działanie dwuargumentowe; pozycja znaku działania.
    Bin {
        op: BinOp,
        line: u32,
        col: u32,
    },
}

/// Wyrażenie arytmetyczne: płaska lista [`Item`] w RPN (wynik shunting-yard, parser.rs).
/// Nie ma tu rekurencji zależnej od głębokości zagnieżdżenia (ani w `Drop`, ani w `Display`).
#[derive(Clone, Debug)]
pub struct Expr {
    pub items: Vec<Item>,
    /// Numer wyrażenia w programie (nadaje [`assign_expr_ids`] po parsowaniu): indeks postaci
    /// skompilowanej w interpreterze. [`Expr::NO_ID`] = jeszcze nie nadany.
    pub id: u32,
}

impl Default for Expr {
    fn default() -> Self {
        Expr::new(Vec::new())
    }
}

/// Równość wyrażeń to równość list RPN (numer jest tylko adresem w programie).
impl PartialEq for Expr {
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}
impl Eq for Expr {}

impl Expr {
    /// Wartość pola `id` przed nadaniem numerów.
    pub const NO_ID: u32 = u32::MAX;

    pub fn new(items: Vec<Item>) -> Self {
        Expr {
            items,
            id: Self::NO_ID,
        }
    }

    /// Ostatni element RPN, czyli korzeń drzewa wyrażenia.
    pub fn root(&self) -> Option<&Item> {
        self.items.last()
    }

    /// Wyrażenie z jednego operandu (np. `start` w `POWTORZ`).
    pub fn single(item: Item) -> Self {
        Expr::new(vec![item])
    }

    /// Dopisuje znak jednoargumentowy na końcu (obejmuje całe wyrażenie).
    pub fn with_sign(mut self, neg: bool, line: u32, col: u32) -> Self {
        self.items.push(if neg {
            Item::Neg { line, col }
        } else {
            Item::Pos { line, col }
        });
        self
    }
}

/// Pełne nawiasowanie, np. `((G◊H)/F)` — do testów i diagnostyki. Iteracyjnie, stosem napisów.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn take(st: &mut Vec<String>, n: usize) -> Vec<String> {
            let at = st.len().saturating_sub(n);
            st.split_off(at)
        }
        let mut st: Vec<String> = Vec::new();
        for it in &self.items {
            let s = match it {
                Item::Num(n) => n.text.clone(),
                Item::Var(n) => n.text.clone(),
                Item::Index { name, argc } => {
                    format!("{}[{}]", name, take(&mut st, *argc).join(","))
                }
                Item::Call { func, argc } => {
                    format!("{}({})", func, take(&mut st, *argc).join(","))
                }
                Item::UserCall { name, args } => {
                    let n = args.iter().filter(|a| matches!(a, ArgSpec::Expr)).count();
                    let mut vals = take(&mut st, n).into_iter();
                    let parts: Vec<String> = args
                        .iter()
                        .map(|a| match a {
                            ArgSpec::Expr => vals.next().unwrap_or_default(),
                            ArgSpec::Block(n) => format!("*{n}"),
                            ArgSpec::Func(n) => format!("{n}()"),
                            ArgSpec::Empty => ".".to_string(),
                        })
                        .collect();
                    format!("{name}({})", parts.join(","))
                }
                Item::Neg { .. } => format!("(-{})", st.pop().unwrap_or_default()),
                Item::Pos { .. } => format!("(+{})", st.pop().unwrap_or_default()),
                Item::Bin { op, .. } => {
                    let r = st.pop().unwrap_or_default();
                    let l = st.pop().unwrap_or_default();
                    format!("({l}{}{r})", op.symbol())
                }
            };
            st.push(s);
        }
        f.write_str(&st.pop().unwrap_or_default())
    }
}

/// Funkcje standardowe ZAM-41 po kluczu 3 znaków (04 §4.1, Dodatek B [G 298–324]).
pub const STANDARD_FUNCTIONS: &[&str] = &[
    "SIN", "COS", "TG", "ASN", "ACS", "ATG", "ARC", "PWK", "PWS", "LN", "EXP", "MAX", "MIN", "MOD",
    "DIV", "SGN", "ABS", "ENT", "SKL", "SUM", "ILN", "CHR", "BTM", "ADR", "ELM", "DOL", "ODL",
    "SEL", "CCC", "CZD", "DRD", "DOD", "ODD", "MND", "DZD", "IKD", "IDK", "ABD",
];

/// Czy nazwa jest funkcją języka (identyfikują pierwsze 3 znaki: `SINUS` = `SIN`, 04 §4).
pub fn is_standard_function(name: &str) -> bool {
    let key = &name[..name.len().min(3)];
    STANDARD_FUNCTIONS.contains(&key)
}

/// Lewa strona przypisania.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LValue {
    Var(Name),
    Elem { name: Name, indices: Vec<Expr> },
}

/// Pozycja listy indeksów w przypisaniu wielokrotnym [G 99].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MultiIndex {
    Expr(Expr),
    /// `=i` — zmienna kontrolująca.
    Control(Name),
}

/// Relacja w `GDY` (`>` i `]` równoważne, [G 85, 87]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rel {
    Greater,
    Equal,
}

/// Element listy `CALKOWITE` [G 64].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclItem {
    Var(Name),
    /// `*A`
    Block(Name),
    /// `F()`
    Func(Name),
}

/// Element listy `CZYTAJ` [G 129].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadItem {
    Var(LValue),
    /// `*A`
    Block(Name),
}

/// Drugi parametr `OTWORZ` [G 160–161, 09 §2.5].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapeFrom {
    /// Brak: MEP od początku taśmy.
    Start,
    /// `*`: MEP po ostatnim zbiorze.
    Star,
    /// Nazwa `x`: nowa metryka w miejsce MEP zbioru `x`.
    Name(Name),
}

/// Rodzaj zdania rozpoznanego, ale nieobsługiwanego w M1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnsupportedKind {
    Keyword(Keyword),
    /// `A [ wyr_log` (przypisanie logiczne).
    LogicAssign,
}

/// Rodzaj parametru formalnego w nagłówku `PODPROGRAM` [G 192, 08 §2.1].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormalKind {
    /// Zmienna prosta (przez wartość).
    Var,
    /// `*B`: blok (przez nazwę).
    Block,
    /// `F()`: funkcja lub podprogram (przez nazwę).
    Func,
}

/// Parametr formalny (argument lub wynik) albo element listy wyników formuły operacyjnej.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formal {
    pub kind: FormalKind,
    pub name: Name,
}

/// Element wyrażenia logicznego w RPN [G 140–151, 04 §5.2].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogItem {
    /// Liczba oktalna (krótka albo długa).
    Const(crate::num::octal::OctWord),
    /// Zmienna prosta.
    Var(Name),
    /// Przesunięcie cykliczne o stałą (dodatnia: w lewo) argumentu na szczycie stosu.
    ShiftConst(i64),
    /// Przesunięcie o wartość zmiennej całkowitej (`neg`: `(-i)`).
    ShiftVar { name: Name, neg: bool },
    /// Iloczyn logiczny `◊`.
    And,
    /// Suma logiczna `+`.
    Or,
    /// Negacja `-`.
    Not,
}

/// Wyrażenie logiczne: lista [`LogItem`] w RPN.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LogExpr {
    pub items: Vec<LogItem>,
}

/// Zdanie.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stmt {
    Assign {
        target: LValue,
        value: Expr,
    },
    /// `A(l1, =i2, …) = w` [G 99].
    AssignMulti {
        name: Name,
        indices: Vec<MultiIndex>,
        value: Expr,
    },
    SkoczDo(Target),
    SkoczWedlug {
        index: Expr,
        targets: Vec<Target>,
    },
    Gdy {
        rel: Rel,
        left: Expr,
        right: Expr,
        then_: Target,
        else_: Target,
    },
    /// `GDY BYL NADMIAR : e1, INACZEJ e2` [G 103–104]: bada i kasuje wskaźnik nadmiaru.
    GdyBylNadmiar {
        then_: Target,
        else_: Target,
    },
    /// `GDY KLUCZ w : e1, INACZEJ e2` [G 105]: stan klucza `w` (0..23) w rejestrze kluczy.
    GdyKlucz {
        key: Expr,
        then_: Target,
        else_: Target,
    },
    /// `POWTORZ [OD e] : i = j (k) l`; `OD e` jest bez znaczenia [G 90], ale zachowane.
    Powtorz {
        from: Option<LabelRef>,
        var: Name,
        start: Expr,
        step: Expr,
        limit: Expr,
    },
    /// `STOP [e]` (G wymaga etykiety, PO 3.5: brak etykiety dopuszczony).
    Stop(Option<Target>),
    /// `KONIEC [: n]`.
    Koniec(Option<u32>),
    /// `DRUKUJ (a1[,a2[,a3]]) : lista`.
    Drukuj {
        params: Vec<Expr>,
        items: Vec<Expr>,
    },
    /// `TEKST` + wiersz dosłowny (wiersze z `Source::take_raw`).
    Tekst {
        lines: Vec<RawLine>,
    },
    /// `TEKST WIERSZY n` + `n` wierszy dosłownych.
    TekstWierszy {
        count: usize,
        lines: Vec<RawLine>,
    },
    Linia(Option<Expr>),
    Spacja(Option<Expr>),
    Strona,
    Czytaj(Vec<ReadItem>),
    Calkowite(Vec<DeclItem>),
    /// `BLOK (w1,…) : nazwy`.
    Blok {
        dims: Vec<Expr>,
        names: Vec<Name>,
    },
    /// `TABLICA (w1,…) : nazwa` i dane do wiersza `*` włącznie (wiersze dosłowne) [G 72].
    Tablica {
        dims: Vec<Expr>,
        name: Name,
        data: Vec<RawLine>,
    },
    /// `TABLICA OKTALNA (w1,…) : nazwa` i dane oktalne do wiersza `*` [G 76–78].
    TablicaOktalna {
        dims: Vec<Expr>,
        name: Name,
        data: Vec<RawLine>,
    },
    /// `PISZ NA BEBEN OD a : lista` [G 152, 09 §1.3].
    PiszNaBeben {
        addr: Expr,
        items: Vec<ReadItem>,
    },
    /// `CZYTAJ Z BEBNA OD a : lista` [G 155, 09 §1.4].
    CzytajZBebna {
        addr: Expr,
        items: Vec<ReadItem>,
    },
    /// `OTWORZ a [, {* | x}] : y [, s [, w]]` [G 160–162, 09 §2.5].
    Otworz {
        station: Expr,
        from: TapeFrom,
        name: Name,
        section: Option<Expr>,
        validity: Option<Expr>,
    },
    /// `ZAPISZ a [, z] : b1,…` (taśma; nie czołówka) [G 163–165, 09 §2.5].
    ZapiszTasma {
        station: Expr,
        first: Option<LValue>,
        blocks: Vec<Name>,
    },
    /// `ZAMKNIJ (S) a` (`end_of_reel`: MKS) albo `ZAMKNIJ (Z) a` (MEK + MKZ) [G 166].
    Zamknij {
        end_of_reel: bool,
        station: Expr,
    },
    /// `ZNAJDZ a : y [, s]` [G 167–168].
    Znajdz {
        station: Expr,
        name: Name,
        section: Option<Expr>,
    },
    /// `POSUN a : n` [G 169].
    Posun {
        station: Expr,
        block: Expr,
    },
    /// `POBIERZ a [, n] : b1,…` [G 170–171].
    Pobierz {
        station: Expr,
        from: Option<Expr>,
        blocks: Vec<Name>,
    },
    /// `ZMIEN a` [G 172–173].
    Zmien(Expr),
    /// Wstawka `JEZYK SAS [:] lista` … `JEZYK SAKO` (wiersze surowe razem z zamykającym) [G 178, 13 §1.1].
    Sas {
        names: Vec<Name>,
        raw: Vec<RawLine>,
    },
    /// `CZYTAJ OKTALNIE : lista` [G 136].
    CzytajOktalnie(Vec<ReadItem>),
    /// `DRUKUJ OKTALNIE : wyrażenia` [G 138].
    DrukujOktalnie(Vec<Expr>),
    /// `CZYTAJ WIERSZ : bloki` [G 134].
    CzytajWiersz(Vec<Name>),
    /// `DRUKUJ WIERSZ : bloki` [G 127].
    DrukujWiersz(Vec<Name>),
    /// `a [ wyrażenie logiczne` [G 140–151].
    LogicAssign {
        target: Name,
        value: LogExpr,
    },
    /// `STRUKTURA (w1,…) : nazwy` [G 79]: nowe zakresy indeksów bloków w czasie wykonania.
    Struktura {
        dims: Vec<Expr>,
        names: Vec<Name>,
    },
    /// `PODPROGRAM : [([w1,…]) =] n [([a1,…])]` [G 192, 08 §2.1]. `formula`: nagłówek ma `=`
    /// (podprogram definiujący formułę operacyjną, nie funkcję) [G 195].
    Podprogram {
        results: Vec<Formal>,
        name: Name,
        args: Vec<Formal>,
        formula: bool,
    },
    /// `WROC` [G 191].
    Wroc,
    /// `PODSTAW : n (a1,…)`: `call` to RPN z wyrażeniami-argumentami i wywołaniem na końcu
    /// ([`Item::UserCall`], [`Item::Index`], [`Item::Call`] albo [`Item::Var`] bez nawiasów) [G 189].
    Podstaw {
        call: Expr,
    },
    /// Formuła operacyjna `([w1,…]) = n [(a1,…)]` [G 180]; `call` jak w [`Stmt::Podstaw`].
    Operacyjna {
        results: Vec<Formal>,
        call: Expr,
    },
    /// `n ( ) = a`: wartość funkcji definiowanej [G 207].
    FuncValue {
        name: Name,
        value: Expr,
    },
    /// `n ( ) [ a`: wartość oktalna (logiczna) funkcji [G 210].
    FuncValueLogic {
        name: Name,
        value: LogExpr,
    },
    /// `ROZDZIAL [:] n` [G 212].
    Rozdzial(u32),
    /// `IDZ DO ROZDZIALU [:] e`; od edycji BCS(A) parametrem jest wyrażenie [G 215, 278, PO 6.5].
    IdzDoRozdzialu(Expr),
    /// `KONIEC ROZDZIALU`: w ZAM-41 zbędne i pomijane [G 327].
    KoniecRozdzialu,
    /// Rozpoznany zwrot lub postać przypisania nieobsługiwana w M1.
    /// `tokens` to tokeny po zwrocie (lub całe zdanie dla przypisań), `raw` — wiersze dosłowne.
    Unsupported {
        kind: UnsupportedKind,
        tokens: Vec<Token>,
        raw: Vec<RawLine>,
    },
}

/// Zdanie z prefiksem: etykiety, gwiazdki, numer wiersza (02 §4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labeled<T> {
    pub labels: Vec<Label>,
    /// Liczba wskaźników zasięgu powtarzania `*` w prefiksie.
    pub stars: u8,
    /// Ile z gwiazdek stoi po etykiecie (skok na etykietę je wykonuje), 05 §6.2 p. 7.
    pub stars_after: u8,
    /// Wiersz źródła, w którym zaczyna się zdanie.
    pub line: u32,
    /// Apostrof/`?` na początku: translacja warunkowa [G 221].
    pub conditional: bool,
    pub node: T,
}

/// Program: czołówka, zdania, dane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    pub header: Vec<HeaderSentence>,
    pub sentences: Vec<Labeled<Stmt>>,
    /// Dane po wierszu `DANE`.
    pub data: Option<String>,
}

/// Wartość całkowita stałej `Int` z tekstu; poza `i64` daje `i64::MAX` (nadmiar przy użyciu).
pub fn int_value(text: &str, kind: NumKind) -> i64 {
    if kind == NumKind::Int {
        text.parse::<i64>().unwrap_or(i64::MAX)
    } else {
        0
    }
}

/// Nadaje wyrażeniom programu kolejne numery od 0 (kolejność zdań i pól w zdaniu); zwraca ich liczbę.
/// Odwiedza dokładnie te wyrażenia, które wylicza [`Stmt::exprs_mut`].
pub fn assign_expr_ids(prog: &mut Program) -> u32 {
    let mut n = 0u32;
    for s in &mut prog.sentences {
        s.node.exprs_mut(&mut |e| {
            e.id = n;
            n += 1;
        });
    }
    n
}

fn lvalue_exprs_mut(l: &mut LValue, f: &mut dyn FnMut(&mut Expr)) {
    if let LValue::Elem { indices, .. } = l {
        indices.iter_mut().for_each(f);
    }
}

fn read_items_exprs_mut(items: &mut [ReadItem], f: &mut dyn FnMut(&mut Expr)) {
    for it in items {
        if let ReadItem::Var(l) = it {
            lvalue_exprs_mut(l, f);
        }
    }
}

impl Stmt {
    /// Wszystkie wyrażenia zdania (te same co `stmt_exprs` interpretera), do zmiany.
    pub fn exprs_mut(&mut self, f: &mut dyn FnMut(&mut Expr)) {
        match self {
            Stmt::Assign { target, value } => {
                lvalue_exprs_mut(target, f);
                f(value);
            }
            Stmt::AssignMulti { indices, value, .. } => {
                for m in indices {
                    if let MultiIndex::Expr(e) = m {
                        f(e);
                    }
                }
                f(value);
            }
            Stmt::SkoczWedlug { index, .. } | Stmt::GdyKlucz { key: index, .. } => f(index),
            Stmt::Gdy { left, right, .. } => {
                f(left);
                f(right);
            }
            Stmt::Powtorz {
                start, step, limit, ..
            } => {
                f(start);
                f(step);
                f(limit);
            }
            Stmt::Drukuj { params, items } => params.iter_mut().chain(items).for_each(f),
            Stmt::Linia(Some(e)) | Stmt::Spacja(Some(e)) => f(e),
            Stmt::Otworz {
                station,
                section,
                validity,
                ..
            } => {
                f(station);
                section.iter_mut().for_each(&mut *f);
                validity.iter_mut().for_each(f);
            }
            Stmt::ZapiszTasma { station, first, .. } => {
                f(station);
                if let Some(l) = first {
                    lvalue_exprs_mut(l, f);
                }
            }
            Stmt::Zamknij { station, .. } | Stmt::Zmien(station) => f(station),
            Stmt::Znajdz {
                station, section, ..
            } => {
                f(station);
                section.iter_mut().for_each(f);
            }
            Stmt::Posun { station, block } => {
                f(station);
                f(block);
            }
            Stmt::Pobierz { station, from, .. } => {
                f(station);
                from.iter_mut().for_each(f);
            }
            Stmt::DrukujOktalnie(items) => items.iter_mut().for_each(f),
            Stmt::Podstaw { call } | Stmt::Operacyjna { call, .. } => f(call),
            Stmt::FuncValue { value, .. } | Stmt::IdzDoRozdzialu(value) => f(value),
            Stmt::Czytaj(items) | Stmt::CzytajOktalnie(items) => read_items_exprs_mut(items, f),
            Stmt::PiszNaBeben { addr, items } | Stmt::CzytajZBebna { addr, items } => {
                f(addr);
                read_items_exprs_mut(items, f);
            }
            Stmt::Blok { dims, .. }
            | Stmt::Tablica { dims, .. }
            | Stmt::TablicaOktalna { dims, .. }
            | Stmt::Struktura { dims, .. } => dims.iter_mut().for_each(f),
            _ => {}
        }
    }
}

#[cfg(test)]
mod key_tests {
    use super::*;
    use crate::versions::before_declaration;

    #[test]
    fn key_distinguishes_lengths_and_matches_text_prefixes() {
        assert_ne!(NameKey::from_text("A"), NameKey::from_text("A0"));
        let n = Name::new("ALFABET".into(), 1, 1);
        assert_eq!(n.key4(), NameKey::from_text("ALFA"));
        assert_eq!(n.key3(), NameKey::from_text("ALF").key3());
        assert_eq!(NameKey::from_text("AL").key3(), NameKey::from_text("AL"));
        assert_eq!(n.key4().text(), "ALFA");
        assert_eq!(n.key3().text(), "ALF");
        assert_eq!(n.key3().func().text(), "ALF()");
        assert_ne!(n.key3().func(), n.key3());
    }

    #[test]
    fn before_declaration_key_matches_text() {
        for t in ["ZETA", "A", "B2", "Q12X"] {
            let b = before_declaration(t).unwrap();
            let k = NameKey::from_text(t).before_declaration().unwrap();
            assert_eq!(k, NameKey::from_text(&b), "{t}");
            assert_eq!(k.text(), b.chars().take(4).collect::<String>());
        }
        assert!(NameKey::from_text("1AB").before_declaration().is_none());
    }

    #[test]
    fn unknown_char_is_safe() {
        assert_ne!(NameKey::from_text("A_"), NameKey::from_text("A"));
    }
}
