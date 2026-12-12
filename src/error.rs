use std::fmt;
use std::fmt::{Display, Formatter};

/// Errors
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[non_exhaustive]
pub enum NumberFmtError {
    /// General formatting error. Mostly from `write!()`
    Fmt,
    /// Integer len of the source is too long.
    FmtLenInt,
    /// Fraction len of the source is too long.
    FmtLenFrac,
    /// Exponent len of the source is too long.
    FmtLenExp,
    /// Number is negative, but there is no place to show.
    FmtNoSign,
    /// Exponent is negative, but there is no place to show.
    FmtNoExpSign,
    /// Invalid escape.
    FmtEsc,
    /// General parse error. Mostly from `FromStr::parse()`
    Parse,
    /// Misplaced decimal separator in the pattern. Invalid decimal separator when parsing.
    ParseInvalidDecimalSep,
    /// Invalid sign in the pattern. Invalid sign when parsing.
    ParseInvalidSign,
    /// Invalid exponent in the pattern. Invalid exponent when parsing.
    ParseInvalidExp,
    /// Invalid exp sign in the pattern. Invalid exp sign when parsing.
    ParseInvalidExpSign,
    /// Unescaped char in the pattern.
    ParseUnescaped,
    /// Invalid digit when parsing.
    ParseInvalidDigit,
    /// Invalid grp sep when parsing.
    ParseInvalidGroupingSep,
    /// Invalid currency symbol when parsing.
    ParseInvalidCurrency,
    /// Invalid separator when parsing.
    ParseInvalidSeparator,
}

impl std::error::Error for NumberFmtError {}

impl Display for NumberFmtError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl From<fmt::Error> for NumberFmtError {
    fn from(_: fmt::Error) -> Self {
        NumberFmtError::Fmt
    }
}
