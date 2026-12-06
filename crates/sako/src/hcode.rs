//! Kody błędów wykonania z Dodatku H [10 §3.2, G 386–390; 07 §5]: jedna tabela dla całego rdzenia.
//!
//! Każdy kod ma krótki opis, skutek (zatrzymuje program albo liczy dalej) i numer przyczyny
//! zakończenia [10 §3.3, G 287] dla kodów zatrzymujących.

use std::fmt;

/// Numer przyczyny zakończenia dla błędu bez własnego numeru: „nielegalny rozkaz” [10 §3.3].
pub const DEFAULT_ERROR_CAUSE: u16 = 511;

macro_rules! hcodes {
    ($( $v:ident $s:literal, stops: $stops:literal, cause: $cause:expr, $desc:literal; )*) => {
        /// Dwuliterowy kod błędu wykonania z Dodatku H.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum HCode { $( $v, )* }

        impl HCode {
            /// Wszystkie kody z Dodatku H.
            pub const ALL: &'static [HCode] = &[ $( HCode::$v, )* ];

            /// Dwie litery kodu, jak w wydruku (`BK`).
            pub fn as_str(self) -> &'static str {
                match self { $( HCode::$v => $s, )* }
            }

            /// Krótki opis sytuacji [10 §3.2].
            pub fn description(self) -> &'static str {
                match self { $( HCode::$v => $desc, )* }
            }

            /// Czy kod domyślnie kończy program (`stop` w tabeli Dodatku H). Wyjątki w kodzie:
            /// `ZP` przy pominiętej cyfrze 8/9 w danych oktalnych liczy dalej [G 390].
            pub fn stops(self) -> bool {
                match self { $( HCode::$v => $stops, )* }
            }

            /// Numer przyczyny zakończenia programu dla kodu zatrzymującego [10 §3.3].
            pub fn cause(self) -> Option<u16> {
                match self { $( HCode::$v => $cause, )* }
            }

            /// Kod o podanych dwóch literach (wielkość liter bez znaczenia).
            pub fn parse(s: &str) -> Option<HCode> {
                HCode::ALL.iter().copied().find(|c| c.as_str().eq_ignore_ascii_case(s))
            }
        }
    };
}

hcodes! {
    Aa "AA", stops: false, cause: None, "nieznormalizowany argument ARC";
    Ac "AC", stops: false, cause: None, "argument ACS/ASN poza przedziałem lub nieznormalizowany argument COS";
    Al "AL", stops: false, cause: None, "argument LN nie jest ułamkowy";
    An "AN", stops: false, cause: None, "argument ASN nie jest ułamkowy";
    Ap "AP", stops: false, cause: None, "argument PWK nie jest ułamkowy lub nieznormalizowany";
    Ar "AR", stops: false, cause: None, "oba argumenty ARC równe zero";
    As "AS", stops: false, cause: None, "argument SIN nie jest ułamkowy";
    At "AT", stops: false, cause: None, "argument TG lub ATG nie jest ułamkowy";
    Au "AU", stops: false, cause: None, "argument ACS nie jest ułamkowy";
    Av "AV", stops: false, cause: None, "argument PWS nie jest ułamkowy";
    Ax "AX", stops: false, cause: None, "argument EXP nie jest ułamkowy";
    Bc "BC", stops: false, cause: None, "błędna postać liczby w CZYTAJ";
    Bk "BK", stops: true, cause: Some(62), "koniec danych w CZYTAJ";
    Ca "CA", stops: false, cause: None, "argument COS nie jest ułamkowy";
    Dl "DL", stops: true, cause: Some(62), "numer urządzenia w DOL poza 0..31";
    Ex "EX", stops: false, cause: None, "wartość EXP poza zakresem ułamkowych";
    Il "IL", stops: false, cause: None, "liczba danych bloku różna od rozmiaru bloku";
    Ln "LN", stops: false, cause: None, "argument LN ujemny lub zero";
    Nc "NC", stops: true, cause: Some(62), "koniec danych w CZYTAJ OKTALNIE";
    Ng "NG", stops: false, cause: None, "gwiazdka zamiast liczby w CZYTAJ";
    Nu "NU", stops: true, cause: Some(62), "koniec danych w CZYTAJ WIERSZ";
    Od "OD", stops: true, cause: Some(62), "numer w ODL poza 0..31";
    Pa "PA", stops: true, cause: Some(0), "za mała PAO lub argument ARC nie jest ułamkowy";
    Pc "PC", stops: false, cause: None, "liczba drukowana nie jest ułamkowa";
    Qq "QQ", stops: true, cause: Some(62), "koniec danych w funkcji CZD";
    Rb "RB", stops: true, cause: Some(3), "rozdział z taśmy nie dał się odczytać";
    Rn "RN", stops: true, cause: Some(2), "nie istnieje rozdział o podanym numerze";
    Se "SE", stops: true, cause: Some(62), "numer w SEL poza 0..31";
    Tg "TG", stops: false, cause: None, "w TG cosinus równy zeru";
    Uw "UW", stops: false, cause: None, "ujemny wykładnik potęgi całkowitej";
    Xc "XC", stops: false, cause: None, "błąd współpracy z taśmą (wg CHR)";
    Xp "XP", stops: false, cause: None, "błąd współpracy z taśmą (wg CHR)";
    Xt "XT", stops: true, cause: Some(62), "błędny numer taśmy";
    Xz "XZ", stops: false, cause: None, "błąd współpracy z taśmą (wg CHR)";
    Zn "ZN", stops: true, cause: Some(77), "nadmiar zmiennoprzecinkowy";
    Zp "ZP", stops: true, cause: Some(77), "niedomiar zmiennoprzecinkowy";
    Zz "ZZ", stops: true, cause: Some(77), "dzielenie przez zero ułamkowe";
}

impl fmt::Display for HCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Numer przyczyny zakończenia dla kodu błędu wykonania [10 §3.2–3.3, G 386–390].
pub fn cause_number(code: Option<HCode>) -> u16 {
    code.and_then(HCode::cause).unwrap_or(DEFAULT_ERROR_CAUSE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn causes_follow_appendix_h() {
        // 10 §3.3
        assert_eq!(cause_number(Some(HCode::Pa)), 0);
        assert_eq!(cause_number(Some(HCode::Rn)), 2);
        assert_eq!(cause_number(Some(HCode::Rb)), 3);
        for c in [
            HCode::Bk,
            HCode::Nc,
            HCode::Nu,
            HCode::Qq,
            HCode::Dl,
            HCode::Od,
            HCode::Se,
            HCode::Xt,
        ] {
            assert_eq!(cause_number(Some(c)), 62);
        }
        for c in [HCode::Zn, HCode::Zp, HCode::Zz] {
            assert_eq!(cause_number(Some(c)), 77);
        }
        assert_eq!(cause_number(Some(HCode::Il)), DEFAULT_ERROR_CAUSE);
        assert_eq!(cause_number(None), DEFAULT_ERROR_CAUSE);
    }

    #[test]
    fn parse_roundtrip() {
        for &c in HCode::ALL {
            assert_eq!(HCode::parse(c.as_str()), Some(c));
            assert_eq!(c.stops(), c.cause().is_some());
        }
        assert_eq!(HCode::parse("zz"), Some(HCode::Zz));
        assert_eq!(HCode::parse("??"), None);
    }
}
