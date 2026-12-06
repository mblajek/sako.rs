//! Formatowanie wydruku `DRUKUJ (a1)` dla liczb całkowitych (07 §2.2, §8.2; [G 111–112]).

use crate::num::int24::Int24;

/// Największa szerokość parametru `a1` [G 111].
const MAX_WIDTH: u32 = 50;

/// `DRUKUJ (a1) : x`: pole `n+1` znaków, `n = min(|a1|, 50)`; znak (`-` albo spacja,
/// plus się nie drukuje) tuż przed pierwszą cyfrą, spacje z lewej; liczba dłuższa niż
/// pole jest drukowana w minimalnej liczbie pozycji (bez ucinania, znak zachowany)
/// [G 111–112, JL 95].
// a1 = 0 jest poza zakresem 1–50 (07 §9 p. 12): przyjmujemy pole bez dopełnienia.
pub fn fmt_int(x: Int24, a1: Int24) -> String {
    let n = a1.to_i32().unsigned_abs().min(MAX_WIDTH) as usize;
    let v = x.to_i32();
    let s = format!("{}{}", if v < 0 { '-' } else { ' ' }, v.unsigned_abs());
    format!("{s:>width$}", width = n + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn i(v: i32) -> Int24 {
        Int24::try_from_i32(v).unwrap()
    }

    #[test]
    fn int_fields() {
        // 07 §7.1 I1, I4, I5, I6 [G 112]
        assert_eq!(fmt_int(i(5), i(3)), "   5");
        assert_eq!(fmt_int(i(-4), i(1)), "-4");
        assert_eq!(fmt_int(i(125), i(1)), " 125");
        assert_eq!(fmt_int(i(-1234), i(1)), "-1234");
        assert_eq!(fmt_int(i(1234), i(100)), format!("{}1234", " ".repeat(47)));
        assert_eq!(fmt_int(i(7), i(51)), format!("{}7", " ".repeat(50)));
        // znak a1 nieistotny [G 111]
        assert_eq!(fmt_int(i(5), i(-3)), "   5");
        // zero [07 §2.2 p. 7]
        assert_eq!(fmt_int(i(0), i(3)), "   0");
    }
}
