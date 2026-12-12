use crate::{NumberFmtError, NumberSymbols};
use std::cell::Cell;
use std::fmt::Write;
use std::str::FromStr;

/// Parse the number only using the symbols for translation.
///
/// Takes ASCII digits and translates a negative sign,
/// the decimal separator and an exponent symbol back to
/// a format that NUM::from_str() will understand.
///
/// Everything not recognized is simply ignored.
///
pub fn parse_sym<F: FromStr>(s: &str, sym: &NumberSymbols) -> Result<F, NumberFmtError> {
    thread_local! {
        static RAW: Cell<String> = const {Cell::new(String::new())};
    }

    let mut raw = RAW.take();

    raw.clear();
    clean_num(s, sym, &mut raw)?;

    match raw.parse::<F>() {
        Ok(v) => {
            RAW.set(raw);
            Ok(v)
        }
        Err(_) => {
            RAW.set(raw);
            Err(NumberFmtError::Parse)
        }
    }
}

/// Get a clean number.
///
/// This skips non-digits in the input string and maps
/// negative_sym to '-' and decimal_sep to '.' in the output string.
fn clean_num<W: Write>(
    formatted: &str,
    sym: &NumberSymbols,
    out: &mut W,
) -> Result<(), NumberFmtError> {
    for c in formatted.chars() {
        if c.is_ascii_digit() {
            out.write_char(c)?;
        } else if c == sym.negative_sym || c == '-' {
            out.write_char('-')?;
        } else if c == sym.decimal_sep {
            out.write_char('.')?;
        } else if c == sym.exponent_lower_sym || c == sym.exponent_upper_sym {
            out.write_char('e')?;
        }
    }
    Ok(())
}
