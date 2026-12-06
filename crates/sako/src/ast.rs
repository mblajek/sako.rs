//! Drzewo składniowe SAKO (docs/interpreter.md §2.4; 04 §9.1; 11 §3.5).
//!
//! Wyrażenia są drzewami [`Expr`]; program to płaska lista zdań [`Labeled<Stmt>`]
//! (rozdziały i podprogramy na razie jako [`Stmt::Unsupported`]).
//! Zdania rozpoznane, lecz nieobsługiwane w M1, trafiają do [`Stmt::Unsupported`],
//! żeby dało się liczyć pokrycie.

use crate::lexer::{Keyword, NumKind, Token};
use crate::source::{HeaderSentence, Label, RawLine};
use std::fmt;

/// Nazwa (zmienna, blok, funkcja) z pozycją w źródle. Tekst jest pełny (wielkie litery);
/// identyfikują pierwsze 4 znaki (zmienne, bloki) lub 3 (funkcje) — [G 32], 02 §10 pkt 7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub text: String,
    pub line: u32,
    pub col: u32,
}

impl Name {
    /// Klucz zmiennej lub bloku (4 znaki).
    pub fn key4(&self) -> &str {
        &self.text[..self.text.len().min(4)]
    }

    /// Klucz funkcji lub podprogramu (3 znaki).
    pub fn key3(&self) -> &str {
        &self.text[..self.text.len().min(3)]
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// Odwołanie do etykiety (`1A`, `2A7`, `77`); klucz to 4 pierwsze znaki.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LabelRef {
    pub text: String,
    pub line: u32,
    pub col: u32,
}

impl LabelRef {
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

/// Argument wywołania podprogramu/funkcji definiowanej (11 §3.3: `arg`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    Expr(Expr),
    /// `*A` — blok przez nazwę.
    Block(Name),
    /// `F()` — funkcja przez nazwę.
    Func(Name),
    /// `.` — pusty argument [G 180].
    Empty,
}

/// Wyrażenie arytmetyczne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Num(Number),
    /// Zmienna prosta (lub zerowy element bloku, 04 §3).
    Var(Name),
    /// `NAZWA(i1, …)` niebędące funkcją standardową: element bloku — albo wywołanie
    /// funkcji definiowanej, co rozstrzyga dopiero analiza (docs/interpreter.md §2.2).
    Index {
        name: Name,
        args: Vec<Expr>,
    },
    /// Funkcja standardowa po nazwie (klucz 3 znaków, [`is_standard_function`]).
    Call {
        func: Name,
        args: Vec<Expr>,
    },
    /// Wywołanie funkcji definiowanej z argumentami specjalnymi (`*A`, `F()`, `.`) lub bez argumentów.
    UserCall {
        name: Name,
        args: Vec<Arg>,
    },
    /// Znak jednoargumentowy obejmujący całe wyrażenie (ZAM-41, 04 §2.4a).
    Neg(Box<Expr>),
    Pos(Box<Expr>),
    Bin {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

/// Pełne nawiasowanie, np. `((G◊H)/F)` — do testów i diagnostyki.
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn list<T: fmt::Display>(f: &mut fmt::Formatter<'_>, v: &[T]) -> fmt::Result {
            for (i, a) in v.iter().enumerate() {
                if i > 0 {
                    f.write_str(",")?;
                }
                write!(f, "{a}")?;
            }
            Ok(())
        }
        match self {
            Expr::Num(n) => f.write_str(&n.text),
            Expr::Var(n) => write!(f, "{n}"),
            Expr::Index { name, args } => {
                write!(f, "{name}[")?;
                list(f, args)?;
                f.write_str("]")
            }
            Expr::Call { func, args } => {
                write!(f, "{func}(")?;
                list(f, args)?;
                f.write_str(")")
            }
            Expr::UserCall { name, args } => {
                write!(f, "{name}(")?;
                list(f, args)?;
                f.write_str(")")
            }
            Expr::Neg(e) => write!(f, "(-{e})"),
            Expr::Pos(e) => write!(f, "(+{e})"),
            Expr::Bin { op, lhs, rhs } => write!(f, "({lhs}{}{rhs})", op.symbol()),
        }
    }
}

impl fmt::Display for Arg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Arg::Expr(e) => write!(f, "{e}"),
            Arg::Block(n) => write!(f, "*{n}"),
            Arg::Func(n) => write!(f, "{n}()"),
            Arg::Empty => f.write_str("."),
        }
    }
}

/// Funkcje standardowe ZAM-41 po kluczu 3 znaków (04 §4.1, Dodatek B [G 298–324]).
const STANDARD_FUNCTIONS: &[&str] = &[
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

/// Rodzaj zdania rozpoznanego, ale nieobsługiwanego w M1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnsupportedKind {
    Keyword(Keyword),
    /// `A [ wyr_log` (przypisanie logiczne).
    LogicAssign,
    /// `( … ) = F(…)` (formuła operacyjna).
    OperationalAssign,
    /// `F( ) = a` lub `F( ) [ …` (wartość funkcji).
    FunctionValueAssign,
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
    /// `POWTORZ [OD e] : i = j (k) l`; `OD e` jest bez znaczenia [G 90], ale zachowane.
    Powtorz {
        from: Option<LabelRef>,
        var: Name,
        start: Expr,
        step: Expr,
        limit: Expr,
    },
    /// `STOP [e]` (G wymaga etykiety, PO — brief dopuszcza brak).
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
