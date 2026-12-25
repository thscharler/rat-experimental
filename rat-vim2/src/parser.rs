mod common;
mod core;
mod normal;
mod visual;

pub mod ctrl;
pub use normal::parse_normal;
pub use visual::parse_visual;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Preliminary,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum ParseResult<T> {
    Incomplete,
    Continue,
    Break(T, Completeness),
}

impl<T> ParseResult<T>
where
    T: PartialEq,
{
    #[inline(always)]
    pub(crate) fn or_else(self, other_fn: impl FnOnce() -> ParseResult<T>) -> ParseResult<T> {
        if self == ParseResult::Continue {
            other_fn()
        } else {
            self
        }
    }
}
