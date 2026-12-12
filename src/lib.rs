#![doc = include_str!("../readme.md")]

use crate::pattern::{Token, parse_pattern};
use pure_rust_locales::locale_match;
#[cfg(feature = "rust_decimal")]
use rust_decimal::Decimal;
use std::fmt;
use std::fmt::{Debug, Display, Formatter, LowerExp, Write as FmtWrite};
use std::str::{FromStr, from_utf8_unchecked};

mod error;
mod fmt_to;
mod parse_fmt;
mod parse_sym;
mod pattern;

pub use crate::error::NumberFmtError;
pub use crate::fmt_to::fmt_to;
pub use crate::parse_fmt::parse_fmt;
pub use crate::parse_sym::parse_sym;
pub use pure_rust_locales::Locale;

pub mod fmt_util {
    //! Exposes some internals that might be useful.
    pub use crate::fmt_to::map_num;
}

/// Symbols for number formatting.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct NumberSymbols {
    /// Decimal separator
    pub decimal_sep: char,
    /// Decimal grouping
    pub decimal_grp: Option<char>,
    /// Minus sign
    pub negative_sym: char,
    /// Plus sign
    pub positive_sym: char,
    /// Exponent
    pub exponent_upper_sym: char,
    /// Exponent
    pub exponent_lower_sym: char,
    /// Currency
    pub currency_sym: CurrencySym,
    // todo: zero-digit, infinity, nan
}

/// Defaults to `NumberSymbols::monetary(Locale::POSIX)`.
impl Default for NumberSymbols {
    fn default() -> Self {
        Self::monetary(Locale::POSIX)
    }
}

impl NumberSymbols {
    /// Same as `NumberSymbols::monetary(Locale::POSIX)`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Uses the locale information provided by `pure_rust_locales`.
    ///
    /// This function sets
    /// * decimal_sep to LC_NUMERIC::DECIMAL_POINT,
    /// * decimal_grp to LC_NUMERIC::THOUSANDS_SEP
    ///
    /// Fills the rest with defaults.
    pub fn numeric(locale: Locale) -> Self {
        Self {
            decimal_sep: first_or(locale_match!(locale => LC_NUMERIC::DECIMAL_POINT), '.'),
            decimal_grp: first_opt(locale_match!(locale => LC_NUMERIC::THOUSANDS_SEP)),
            negative_sym: '-',
            positive_sym: ' ',
            exponent_upper_sym: 'E',
            exponent_lower_sym: 'e',
            currency_sym: CurrencySym::new("$"),
        }
    }

    /// Uses the locale information provided by `pure_rust_locales`.
    ///
    /// This function sets
    /// * decimal_sep to LC_MONETARY::MON_DECIMAL_POINT,
    /// * decimal_grp to LC_MONETARY::MON_THOUSANDS_SEP
    /// * negative_sym to LC_MONETARY::NEGATIVE_SIGN
    /// * positive_sym to LC_MONETARY::POSITIVE_SIGN
    /// * currency_sym to LC_MONETARY::CURRENCY_SYMBOL
    ///
    /// Fills the rest with defaults.
    pub fn monetary(locale: Locale) -> Self {
        Self {
            decimal_sep: first_or(locale_match!(locale => LC_MONETARY::MON_DECIMAL_POINT), '.'),
            decimal_grp: first_opt(locale_match!(locale => LC_MONETARY::MON_THOUSANDS_SEP)),
            negative_sym: first_or(locale_match!(locale => LC_MONETARY::NEGATIVE_SIGN), '-'),
            positive_sym: first_or(locale_match!(locale => LC_MONETARY::POSITIVE_SIGN), ' '),
            exponent_upper_sym: 'E',
            exponent_lower_sym: 'e',
            currency_sym: CurrencySym::new(locale_match!(locale => LC_MONETARY::CURRENCY_SYMBOL)),
        }
    }

    /// Uses the locale information provided by `pure_rust_locales`.
    ///
    /// This function sets
    /// * decimal_sep to LC_MONETARY::MON_DECIMAL_POINT,
    /// * decimal_grp to LC_MONETARY::MON_THOUSANDS_SEP
    /// * negative_sym to LC_MONETARY::NEGATIVE_SIGN
    /// * positive_sym to LC_MONETARY::POSITIVE_SIGN
    /// * currency_sym to LC_MONETARY::INT_CURR_SYMBOL
    ///
    /// Fills the rest with defaults.
    pub fn int_monetary(locale: Locale) -> Self {
        Self {
            decimal_sep: first_or(locale_match!(locale => LC_MONETARY::MON_DECIMAL_POINT), '.'),
            decimal_grp: first_opt(locale_match!(locale => LC_MONETARY::MON_THOUSANDS_SEP)),
            negative_sym: first_or(locale_match!(locale => LC_MONETARY::NEGATIVE_SIGN), '-'),
            positive_sym: first_or(locale_match!(locale => LC_MONETARY::POSITIVE_SIGN), ' '),
            exponent_upper_sym: 'E',
            exponent_lower_sym: 'e',
            currency_sym: CurrencySym::new(locale_match!(locale => LC_MONETARY::INT_CURR_SYMBOL)),
        }
    }
}

// first char or default
#[inline]
fn first_or(s: &str, default: char) -> char {
    s.chars().next().unwrap_or(default)
}

// first char or default
#[inline]
fn first_opt(s: &str) -> Option<char> {
    s.chars().next()
}

/// Currency symbol.
/// Const constructable short inline string.
#[derive(PartialEq, Eq, Clone, Copy)]
pub struct CurrencySym {
    len: u8,
    sym: [u8; 16],
}

impl Debug for CurrencySym {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_struct("CurrencySym")
            .field("len", &self.len)
            .field("sym", &self.as_str())
            .finish()
    }
}

impl CurrencySym {
    /// New currency symbol.
    pub const fn new(src: &str) -> Self {
        let mut sym = [0u8; 16];

        let src = src.as_bytes();
        let src_len = src.len();

        assert!(src_len <= 16);

        let mut i = 0;
        while i < src_len && i < 16 {
            sym[i] = src[i];
            i += 1;
        }

        CurrencySym {
            len: src_len as u8,
            sym,
        }
    }

    /// Convert back to &str
    pub fn as_str(&self) -> &str {
        // Safety:
        // Copied from &str and never modified.
        unsafe { from_utf8_unchecked(&self.sym[..self.len as usize]) }
    }

    /// Symbol len.
    pub const fn len(&self) -> usize {
        self.len as usize
    }

    /// Symbol empty.
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl Display for CurrencySym {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl<'a> From<&'a str> for CurrencySym {
    fn from(value: &'a str) -> Self {
        CurrencySym::new(value)
    }
}

/// Holds the pattern for the number format and some additional data.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct NumberFormat {
    /// Minimum position where a sign can be placed. Just left of a `Token::Digit0`
    min_int_sign: u8,
    /// Number of integer digits.
    len_int: u8,

    /// Decides which std-format is used. If true it's `{:e}` otherwise plain `{}`
    has_exp: bool,
    /// Has an exponent with a '0' pattern.
    has_exp_0: bool,
    /// Minimum position where a sign can be placed. Just left of a `Token::Digit0`
    min_exp_sign: u8,
    /// Number of exponent digits
    len_exp: u8,

    /// Has a fraction with a '0' pattern.
    has_frac_0: bool,
    /// The required precision for this format. Is used for the underlying std-format.
    len_frac: u8,

    /// Tokens.
    tok: Vec<Token>,
    /// Symbols.
    sym: NumberSymbols,
}

impl Display for NumberFormat {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for t in &self.tok {
            match t {
                Token::Digit0(_, _) => write!(f, "0")?,
                Token::Digit(_, _) => write!(f, "9")?,
                Token::Numeric(_, _, _) => write!(f, "#")?,
                Token::SignInt => write!(f, "-")?,
                Token::PlusInt => write!(f, "+")?,
                Token::DecimalSep => write!(f, ".")?,
                Token::DecimalSepAlways => write!(f, ":")?,
                Token::GroupingSep(_, _) => write!(f, ",")?,
                Token::ExponentUpper => write!(f, "E")?,
                Token::ExponentLower => write!(f, "e")?,
                Token::SignExp => write!(f, "-")?,
                Token::PlusExp => write!(f, "+")?,
                Token::Currency => write!(f, "$")?,
                Token::Separator(c) => {
                    if *c < '\u{0100}' {
                        write!(f, "\\")?;
                    }
                    write!(f, "{}", *c)?;
                }
            }
        }
        Ok(())
    }
}

impl NumberFormat {
    /// New format from pattern.
    ///
    /// __Error__
    ///
    /// This will fail if the pattern would need to write digits
    /// to an offset >= 256 bytes.
    #[inline]
    pub fn new<S: AsRef<str>>(pattern: S) -> Result<Self, NumberFmtError> {
        parse_pattern(pattern.as_ref(), NumberSymbols::default())
    }

    /// New format from pattern + symbols
    ///
    /// __Error__
    ///
    /// This will fail if the pattern would need to write digits
    /// to an offset >= 256 bytes.
    #[inline]
    pub fn news<S: AsRef<str>>(pattern: S, sym: NumberSymbols) -> Result<Self, NumberFmtError> {
        parse_pattern(pattern.as_ref(), sym)
    }

    /// Symbols
    #[inline]
    pub fn sym(&self) -> &NumberSymbols {
        &self.sym
    }

    /// Formats and dumps any error.
    ///
    /// __Caution__
    ///
    /// The error is written to the result string using {:?}.
    /// So this one may be convenient in some situations, but not all.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt_u<Number: LowerExp + Display>(&self, number: Number) -> String {
        let mut out = String::new();
        match fmt_to(number, self, &mut out) {
            Ok(_) => {}
            Err(e) => {
                out.clear();
                _ = write!(out, "{:?}", e);
            }
        }
        out
    }

    /// Formats and dumps any error.
    ///
    /// __Caution__
    ///
    /// The error is written to the result string using {:?}.
    /// So this one may be convenient in some situations, but not all.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt_u_to<Number: LowerExp + Display>(&self, number: Number, out: &mut String) {
        match fmt_to(number, self, out) {
            Ok(_) => {}
            Err(e) => {
                out.clear();
                _ = write!(out, "{:?}", e);
            }
        }
    }

    /// Formats.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt<Number: LowerExp + Display>(
        &self,
        number: Number,
    ) -> Result<String, NumberFmtError> {
        let mut out = String::new();
        fmt_to(number, self, &mut out)?;
        Ok(out)
    }

    /// Formats to a buffer.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt_to<Number: LowerExp + Display, W: FmtWrite>(
        &self,
        number: Number,
        out: &mut W,
    ) -> Result<(), NumberFmtError> {
        fmt_to(number, self, out)
    }

    /// Parse using the exact format.
    ///
    /// __Error__
    ///
    /// This will fail if the string doesn't **exactly** match the pattern.
    /// Use [parse_sym] if you need more flexibility.
    #[inline]
    pub fn parse<F: FromStr>(&self, s: &str) -> Result<F, NumberFmtError> {
        parse_fmt(s, self)
    }
}

/// A variant of the number-format with an internal buffer.
///
/// Returns `&str` instead of String.
#[derive(Debug, Default, Clone, Eq)]
pub struct BufferedFormat {
    buf: String,
    format: NumberFormat,
}

impl PartialEq for BufferedFormat {
    fn eq(&self, other: &Self) -> bool {
        self.format.eq(&other.format)
    }
}

impl BufferedFormat {
    /// New format from pattern.
    ///
    /// __Error__
    ///
    /// This will fail if the pattern would need to write digits
    /// to an offset >= 256 bytes.
    #[inline]
    pub fn new<S: AsRef<str>>(pattern: S) -> Result<Self, NumberFmtError> {
        Ok(Self {
            buf: Default::default(),
            format: parse_pattern(pattern.as_ref(), NumberSymbols::default())?,
        })
    }

    /// New format from pattern + symbols
    ///
    /// __Error__
    ///
    /// This will fail if the pattern would need to write digits
    /// to an offset >= 256 bytes.
    #[inline]
    pub fn news<S: AsRef<str>>(pattern: S, sym: NumberSymbols) -> Result<Self, NumberFmtError> {
        Ok(Self {
            buf: Default::default(),
            format: parse_pattern(pattern.as_ref(), sym)?,
        })
    }

    /// Symbols
    #[inline]
    pub fn sym(&self) -> &NumberSymbols {
        &self.format.sym
    }

    /// Formats and dumps any error.
    ///
    /// __Return__
    ///
    /// Returns a reference to an internal buffer.
    ///
    /// __Caution__
    ///
    /// The error is written to the result string using {:?}.
    /// So this one may be convenient in some situations, but not all.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt_u<Number: LowerExp + Display>(&mut self, number: Number) -> &str {
        self.buf.clear();
        match fmt_to(number, &self.format, &mut self.buf) {
            Ok(_) => {}
            Err(e) => {
                self.buf.clear();
                _ = write!(self.buf, "{:?}", e);
            }
        }
        &self.buf
    }

    /// Formats to an internal buffer and returns a reference.
    ///
    /// __Error__
    ///
    /// This will fail if the number produces and intermediary string
    /// longer than 256 bytes.
    #[inline]
    pub fn fmt<Number: LowerExp + Display>(
        &mut self,
        number: Number,
    ) -> Result<&str, NumberFmtError> {
        fmt_to(number, &self.format, &mut self.buf)?;
        Ok(&self.buf)
    }

    /// Parse using the exact format.
    ///
    /// __Error__
    ///
    /// This will fail if the string doesn't **exactly** match the pattern.
    /// Use [parse_sym] if you need more flexibility.
    #[inline]
    pub fn parse<F: FromStr>(&self, s: &str) -> Result<F, NumberFmtError> {
        parse_fmt(s, &self.format)
    }
}

/// Format a Number according to the format string.
/// Uses the default symbols.
///
/// __Error__
///
/// This will fail if the pattern would need to write digits
/// to an offset >= 256 bytes.
///
/// This will fail if the number produces and intermediary string
/// longer than 256 bytes.
pub fn format<Number: LowerExp + Display>(
    number: Number,
    pattern: &str,
) -> Result<String, NumberFmtError> {
    let fmt = NumberFormat::new(pattern)?;
    let mut out = String::new();
    fmt_to(number, &fmt, &mut out)?;
    Ok(out)
}

/// Format a Number according to the format string.
///
/// __Error__
///
/// This will fail if the pattern would need to write digits
/// to an offset >= 256 bytes.
///
/// This will fail if the number produces and intermediary string
/// longer than 256 bytes.
pub fn formats<Number: LowerExp + Display>(
    number: Number,
    pattern: &str,
    sym: &NumberSymbols,
) -> Result<String, NumberFmtError> {
    let format = NumberFormat::news(pattern, *sym)?;
    let mut out = String::new();
    fmt_to(number, &format, &mut out)?;
    Ok(out)
}

/// Parse the number according to the exact format.
///
/// __Error__
///
/// This will fail if the string doesn't **exactly** match the pattern.
/// Use [parse_sym] if you need more flexibility.
pub fn parse_format<F: FromStr>(
    s: &str,
    pattern: &str,
    sym: &NumberSymbols,
) -> Result<F, NumberFmtError> {
    let format = NumberFormat::news(pattern, *sym)?;
    parse_fmt(s, &format)
}
