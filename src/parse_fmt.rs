use crate::pattern::{Mode, Token};
use crate::{NumberFmtError, NumberFormat};
use std::cell::Cell;
use std::fmt::Write;
use std::str::FromStr;

/// Parse the number according to the exact format.
pub fn parse_fmt<F: FromStr>(s: &str, fmt: &NumberFormat) -> Result<F, NumberFmtError> {
    thread_local! {
        static RAW: Cell<String> = const {Cell::new(String::new())};
    }

    let mut raw = RAW.take();

    raw.clear();
    unmap_num(s, fmt, &mut raw)?;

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

/// Unmap the formatted string back to a format that `f64::parse()` can understand.
fn unmap_num<W: Write>(
    formatted: &str,
    format: &NumberFormat,
    out: &mut W,
) -> Result<(), NumberFmtError> {
    let sym = &format.sym;

    let mut buf_sign = String::new();
    let mut buf_int = String::new();
    let mut buf_frac = String::new();
    let mut buf_exp_sign = String::new();
    let mut buf_exp = String::new();

    let mut it = format.tok.iter();
    let mut jt = formatted.chars();

    let mut t;
    let mut c = None;
    let mut consumed = true;
    loop {
        t = it.next();
        if consumed {
            c = jt.next();
        } else {
            consumed = true;
        }

        if t.is_none() && c.is_some() {
            return Err(NumberFmtError::Parse);
        } else if t.is_some() && c.is_none() {
            if matches!(t, Some(Token::GroupingSep(_, _)))
                && sym.decimal_grp.is_none()
                && it.next().is_none()
            {
                // special case: terminating grouping separator
                // with '' as symbol.
                break;
            } else if matches!(t, Some(Token::Currency))
                && sym.currency_sym.is_empty()
                && it.next().is_none()
            {
                // special case: empty currency at end of string.
                break;
            } else {
                return Err(NumberFmtError::Parse);
            }
        } else if t.is_none() && c.is_none() {
            break;
        }

        let t = t.expect("token");
        let c = c.expect("char");

        match t {
            Token::SignInt => {
                if c == sym.negative_sym {
                    buf_sign.push('-');
                } else if c == sym.positive_sym {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidSign);
                }
            }
            Token::PlusInt => {
                if c == '-' {
                    buf_sign.push('-');
                } else if c == '+' {
                    buf_sign.push('+');
                } else {
                    return Err(NumberFmtError::ParseInvalidSign);
                }
            }
            Token::Digit0(Mode::Integer, _) => {
                if c.is_ascii_digit() {
                    buf_int.push(c);
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Digit(Mode::Integer, _) => {
                if c.is_ascii_digit() {
                    buf_int.push(c);
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Numeric(Mode::Integer, _, _) => {
                if c.is_ascii_digit() {
                    buf_int.push(c);
                } else if c == sym.negative_sym {
                    buf_sign.push('-');
                } else if c == sym.positive_sym || c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::GroupingSep(_, _) => {
                if let Some(decimal_grp) = sym.decimal_grp {
                    if c == decimal_grp {
                        // ok
                    } else if c == sym.negative_sym {
                        buf_sign.push('-');
                    } else if c == sym.positive_sym || c == ' ' {
                        // ok
                    } else {
                        return Err(NumberFmtError::ParseInvalidGroupingSep);
                    }
                } else {
                    consumed = false;
                }
            }
            Token::DecimalSep => {
                if c == sym.decimal_sep {
                    buf_frac.push('.');
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDecimalSep);
                }
            }
            Token::DecimalSepAlways => {
                if c == sym.decimal_sep {
                    buf_frac.push('.');
                } else {
                    return Err(NumberFmtError::ParseInvalidDecimalSep);
                }
            }
            Token::Digit0(Mode::Fraction, _) => {
                if c.is_ascii_digit() {
                    buf_frac.push(c);
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Digit(Mode::Fraction, _) => {
                if c.is_ascii_digit() {
                    buf_frac.push(c);
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Numeric(Mode::Fraction, _, _) => {
                if c.is_ascii_digit() {
                    buf_frac.push(c);
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::ExponentUpper => {
                if c == sym.exponent_upper_sym {
                    // ok
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidExp);
                }
            }
            Token::ExponentLower => {
                if c == sym.exponent_lower_sym {
                    // ok
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidExp);
                }
            }
            Token::Digit0(Mode::Exponent, _) => {
                if c.is_ascii_digit() {
                    buf_exp.push(c);
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Digit(Mode::Exponent, _) => {
                if c.is_ascii_digit() {
                    buf_exp.push(c);
                } else if c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::Numeric(Mode::Exponent, _, _) => {
                if c.is_ascii_digit() {
                    buf_exp.push(c);
                } else if c == sym.negative_sym {
                    buf_exp_sign.push('-');
                } else if c == sym.positive_sym || c == ' ' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidDigit);
                }
            }
            Token::SignExp => {
                if c == sym.negative_sym {
                    buf_exp_sign.push('-');
                } else if c == sym.positive_sym || c == '+' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidExpSign);
                }
            }
            Token::PlusExp => {
                if c == '-' {
                    buf_exp_sign.push('-');
                } else if c == '+' {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidExpSign);
                }
            }

            Token::Currency => {
                let mut kt = sym.currency_sym.as_str().chars();

                let sym_char = kt.next();
                // empty symbol is ok.
                if sym_char.is_none() {
                    consumed = false;
                    continue;
                }

                if Some(c) != sym_char {
                    return Err(NumberFmtError::ParseInvalidCurrency);
                }

                loop {
                    match kt.next() {
                        None => {
                            break;
                        }
                        Some(sym_char) => {
                            let Some(c) = jt.next() else {
                                return Err(NumberFmtError::ParseInvalidCurrency);
                            };
                            if c != sym_char {
                                return Err(NumberFmtError::ParseInvalidCurrency);
                            }
                        }
                    }
                }
            }

            Token::Separator(sep) => {
                if c == *sep {
                    // ok
                } else {
                    return Err(NumberFmtError::ParseInvalidSeparator);
                }
            }
        }
    }

    out.write_str(buf_sign.as_str())?;
    out.write_str(buf_int.as_str())?;
    out.write_str(buf_frac.as_str())?;
    if !buf_exp.is_empty() {
        out.write_char('e')?;
    }
    out.write_str(buf_exp_sign.as_str())?;
    out.write_str(buf_exp.as_str())?;

    Ok(())
}
