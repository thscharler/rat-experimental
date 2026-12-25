use crate::Vim;
use crate::parser::Completeness::{Completed, Preliminary};
use crate::parser::{Completeness, ParseResult};

pub(super) trait ParseVim
where
    Self: Sized,
{
    #[inline(always)]
    fn completed(self) -> ParseResult<Self> {
        ParseResult::Break(self, Completed)
    }

    #[inline(always)]
    fn preliminary(self) -> ParseResult<Self> {
        ParseResult::Break(self, Preliminary)
    }

    #[inline(always)]
    fn completed_with(self, completeness: Completeness) -> ParseResult<Self> {
        ParseResult::Break(self, completeness)
    }
}

impl ParseVim for Vim {}

#[inline(always)]
pub(super) fn ch_next(text: &str) -> Option<(char, &'_ str)> {
    let text_bytes = text.as_bytes();
    let len_bytes = text_bytes.len();

    if len_bytes == 0 {
        return None;
    }

    let idx = if len_bytes > 0 && (text_bytes[0] as i8) >= -0x40 {
        1usize //
    } else if len_bytes > 1 && (text_bytes[1] as i8) >= -0x40 {
        2usize //
    } else if len_bytes > 2 && (text_bytes[2] as i8) >= -0x40 {
        3usize //
    } else if len_bytes > 3 {
        4usize //
    } else {
        unreachable!();
    };

    let (first, rest) = text.split_at(idx);
    let first = from_utf8(first.as_bytes());

    Some((first, rest))
}

/// Decode the UTF-8 bytes for a single character.
///
/// # Panics
///
/// Panics if `code_units` is empty, longer than four bytes, invalid UTF-8,
/// or encodes more than one character.
#[inline]
fn from_utf8(code_units: &[u8]) -> char {
    debug_assert!((1..=4).contains(&code_units.len()));

    let b0 = code_units[0];
    let code_point = match code_units.len() {
        1 => {
            debug_assert!(b0 <= 0b0111_1111, "invalid UTF-8 code units");
            b0 as u32
        }
        2 => {
            let b1 = code_units[1];
            debug_assert!(
                (0b1100_0010..=0b1101_1111).contains(&b0),
                "invalid UTF-8 code units"
            );
            debug_assert!(b1 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            (((b0 & 0b0001_1111) as u32) << 6) | (b1 & 0b0011_1111) as u32
        }
        3 => {
            let b1 = code_units[1];
            let b2 = code_units[2];
            debug_assert!(
                (0b1110_0000..=0b1110_1111).contains(&b0),
                "invalid UTF-8 code units"
            );
            debug_assert!(b1 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            debug_assert!(b2 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            (((b0 & 0b0000_1111) as u32) << 12)
                | (((b1 & 0b0011_1111) as u32) << 6)
                | (b2 & 0b0011_1111) as u32
        }
        4 => {
            let b1 = code_units[1];
            let b2 = code_units[2];
            let b3 = code_units[3];
            debug_assert!(
                (0b1111_0000..=0b1111_0100).contains(&b0),
                "invalid UTF-8 code units"
            );
            debug_assert!(b1 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            debug_assert!(b2 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            debug_assert!(b3 & 0b1100_0000 == 0b1000_0000, "invalid UTF-8 code units");
            (((b0 & 0b0000_0111) as u32) << 18)
                | (((b1 & 0b0011_1111) as u32) << 12)
                | (((b2 & 0b0011_1111) as u32) << 6)
                | (b3 & 0b0011_1111) as u32
        }
        _ => unreachable!(),
    };

    let min_code_point = match code_units.len() {
        1 => 0,
        2 => 0b1000_0000,
        3 => 0b1000_0000_0000,
        4 => 0b1_0000_0000_0000_0000,
        _ => unreachable!(),
    };
    debug_assert!(code_point >= min_code_point, "invalid UTF-8 code units");

    char::from_u32(code_point).expect("invalid UTF-8 code units")
}

#[inline(always)]
pub(super) fn parse_continue<T>() -> ParseResult<T> {
    ParseResult::Continue
}

#[inline(always)]
pub(super) fn parse_incomplete<T>() -> ParseResult<T> {
    ParseResult::Incomplete
}

/// Get a token or return as 'incomplete'
#[macro_export]
macro_rules! token {
    (break $cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        tok
    }};
    (break $cmd:expr, $cmp:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        if $cmp != tok {
            return parse_continue();
        }
    }};
    ($cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::parse_incomplete();
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        tok
    }};
    ($cmd:expr, $cmp:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::parse_incomplete();
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        if $cmp != tok {
            return parse_continue();
        }
    }};
}

#[macro_export]
macro_rules! peek {
    (break $cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        (tok, rest)
    }};
    (break $cmd:expr, $cmp:expr) => {{
        let Some((tok, _rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        if $cmp != tok {
            return parse_continue();
        }
    }};
    ($cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::parse_incomplete();
        };
        (tok, rest)
    }};
    ($cmd:expr, $cmp:expr) => {{
        let Some((tok, _rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::parse_incomplete();
        };
        if $cmp != tok {
            return parse_continue();
        }
    }};
}
