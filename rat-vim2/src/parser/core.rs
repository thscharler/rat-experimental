use crate::Vim;
use crate::parser::Completeness::{Completed, Preliminary};
use crate::parser::{Completeness, ParseResult};

pub(super) trait ParseVim
where
    Self: Sized,
{
    #[inline(always)]
    fn complete(self) -> ParseResult<Self> {
        ParseResult::Parsed(self, Completed)
    }

    #[inline(always)]
    fn preliminary(self) -> ParseResult<Self> {
        ParseResult::Parsed(self, Preliminary)
    }

    #[inline(always)]
    fn parsed(self, completeness: Completeness) -> ParseResult<Self> {
        ParseResult::Parsed(self, completeness)
    }
}

impl ParseVim for Vim {}

#[inline(always)]
pub(super) fn ch_next(text: &str) -> Option<(char, &'_ str)> {
    let mut iter = text.chars();
    let first = iter.next()?;
    let rest = iter.as_str();
    Some((first, rest))
}

#[inline(always)]
pub(super) fn unknown<T>() -> ParseResult<T> {
    ParseResult::Unknown
}

#[inline(always)]
pub(super) fn incomplete<T>() -> ParseResult<T> {
    ParseResult::Incomplete
}

#[macro_export]
macro_rules! flow {
    ($x:expr) => {{
        let r = $x;
        if r != ParseResult::Unknown {
            return r;
        }
    }};
}

#[macro_export]
macro_rules! token {
    ($cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::incomplete();
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        tok
    }};
}

#[macro_export]
macro_rules! expect_token {
    ($tok:expr, $cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::incomplete();
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        if $tok != tok {
            return ParseResult::Unknown;
        }
    }};
}

#[macro_export]
macro_rules! token_or_break {
    ($cmd:expr) => {{
        let Some((tok, rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        #[allow(unused_assignments)]
        {
            $cmd = rest;
        }
        tok
    }};
}

#[macro_export]
macro_rules! peek_token {
    ($cmd:expr) => {{
        let Some((tok, _rest)) = crate::parser::core::ch_next($cmd) else {
            return crate::parser::core::incomplete();
        };
        tok
    }};
}

#[macro_export]
macro_rules! peek_token_or_break {
    ($cmd:expr) => {{
        let Some((tok, _rest)) = crate::parser::core::ch_next($cmd) else {
            break;
        };
        tok
    }};
}
