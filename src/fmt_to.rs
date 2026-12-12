use crate::pattern::{Mode, Token};
use crate::{NumberFmtError, NumberFormat};
use memchr::memchr;
use std::cell::Cell;
use std::cmp::max;
use std::fmt::{Display, LowerExp, Write};

/// Formats the number and writes the result to a buffer.
///
/// __Error__
///
/// This will fail if the number produces and intermediary string
/// longer than 256 bytes.
pub fn fmt_to<W: Write, Number: LowerExp + Display>(
    number: Number,
    format: &NumberFormat,
    out: &mut W,
) -> Result<(), NumberFmtError> {
    thread_local! {
        static RAW: Cell<String> = const {Cell::new(String::new())};
    }

    let mut raw = RAW.take();

    raw.clear();
    let res = if format.has_exp {
        write!(raw, "{:.*e}", format.len_frac as usize, number).map_err(|_| NumberFmtError::Fmt)?;
        map_num::<_, true>(raw.as_str(), format, out)
    } else {
        write!(raw, "{:.*}", format.len_frac as usize, number).map_err(|_| NumberFmtError::Fmt)?;
        map_num::<_, false>(raw.as_str(), format, out)
    };

    match res {
        Ok(v) => {
            RAW.set(raw);
            Ok(v)
        }
        Err(e) => {
            RAW.set(raw);
            Err(e)
        }
    }
}

/// Takes a raw number string and applies the format.
///
/// The raw number should be in a format produced by the format! macro. decimal point is '.',
/// exponent is 'e' and negative sign is '-'.
#[inline]
pub fn map_num<W: Write, const EXP: bool>(
    raw: &str,
    format: &NumberFormat,
    out: &mut W,
) -> Result<(), NumberFmtError> {
    if raw.len() >= 256 {
        return Err(NumberFmtError::Parse);
    }

    let sym = &format.sym;

    let (raw_sign, raw_int, raw_frac, raw_exp_sign, raw_exp) = split_num(raw);

    // locale mapping

    // grouping
    let skip_group = sym.decimal_grp.is_none();
    let disp_decimal_grp = sym.decimal_grp.unwrap_or(' ');

    // sign
    let disp_sign = if raw_sign.is_empty() {
        sym.positive_sym
    } else {
        sym.negative_sym
    };

    // integer
    let int = raw_int.as_bytes();
    let len_int = int.len() as u8;
    if len_int > format.len_int {
        return Err(NumberFmtError::FmtLenInt);
    }

    // dec-sep
    let disp_decimal_sep = if !raw_frac.is_empty() || format.has_frac_0 {
        sym.decimal_sep
    } else {
        ' '
    };

    // fraction
    let frac = raw_frac.as_bytes();
    let len_frac = frac.len() as u8;

    // exponent sign
    let len_exp_sign = raw_exp_sign.len() as u8;

    // exponent
    let exp = raw_exp.as_bytes();
    let len_exp = exp.len() as u8;

    let (disp_exp_upper, disp_exp_lower, disp_exp_sign, shift_exp_n, shift_exp_pos) = if EXP {
        let disp_exp_upper = if !raw_exp.is_empty() || format.has_exp_0 {
            sym.exponent_upper_sym
        } else {
            ' '
        };
        let disp_exp_lower = if !raw_exp.is_empty() || format.has_exp_0 {
            sym.exponent_lower_sym
        } else {
            ' '
        };
        let disp_exp_sign = if raw_exp_sign.is_empty() {
            sym.positive_sym
        } else {
            sym.negative_sym
        };

        if len_exp > format.len_exp {
            return Err(NumberFmtError::FmtLenExp);
        }
        // not enough space for the exponent
        if max(len_exp, format.min_exp_sign) + len_exp_sign > format.len_exp {
            return Err(NumberFmtError::FmtLenExp);
        }
        // left shift the exponent and fill the rest with ' '.
        let shift_exp_n = format.len_exp - max(len_exp, format.min_exp_sign) - len_exp_sign;
        let shift_exp_pos = max(len_exp, format.min_exp_sign) + len_exp_sign;

        (
            disp_exp_upper,
            disp_exp_lower,
            disp_exp_sign,
            shift_exp_n,
            shift_exp_pos,
        )
    } else {
        (' ', ' ', ' ', 0, 0)
    };

    let mut used_sign = false;
    let mut used_exp_sign = false;

    for m in format.tok.iter() {
        match m {
            Token::SignInt => {
                debug_assert!(!used_sign);
                out.write_char(disp_sign)?;
                used_sign = true;
            }
            Token::PlusInt => {
                debug_assert!(!used_sign);
                if raw_sign.is_empty() {
                    out.write_char('+')?;
                } else {
                    out.write_char('-')?;
                }
                used_sign = true;
            }
            Token::GroupingSep(i, can_be_sign) => {
                if skip_group {
                    // noop
                } else if len_int > *i {
                    out.write_char(disp_decimal_grp)?;
                } else if *can_be_sign && max(len_int, format.min_int_sign) == *i {
                    debug_assert!(!used_sign);
                    out.write_char(disp_sign)?;
                    used_sign = true;
                } else {
                    out.write_char(' ')?;
                }
            }
            Token::Digit0(Mode::Integer, i) => {
                if len_int > *i {
                    out.write_char(int[(len_int - i - 1) as usize] as char)?;
                } else {
                    out.write_char('0')?;
                }
            }
            Token::Digit(Mode::Integer, i) => {
                if len_int > *i {
                    out.write_char(int[(len_int - i - 1) as usize] as char)?;
                } else {
                    out.write_char(' ')?;
                }
            }
            Token::Numeric(Mode::Integer, i, can_be_sign) => {
                if len_int > *i {
                    out.write_char(int[(len_int - i - 1) as usize] as char)?;
                } else if *can_be_sign && max(len_int, format.min_int_sign) == *i {
                    debug_assert!(!used_sign);
                    out.write_char(disp_sign)?;
                    used_sign = true;
                } else {
                    out.write_char(' ')?;
                }
            }
            Token::DecimalSep => {
                out.write_char(disp_decimal_sep)?;
            }
            Token::DecimalSepAlways => {
                out.write_char(sym.decimal_sep)?;
            }
            Token::Digit0(Mode::Fraction, i) => {
                if len_frac > *i {
                    out.write_char(frac[*i as usize] as char)?;
                } else {
                    out.write_char('0')?;
                }
            }
            Token::Digit(Mode::Fraction, i) => {
                if len_frac > *i {
                    out.write_char(frac[*i as usize] as char)?;
                } else {
                    out.write_char(' ')?;
                }
            }
            Token::Numeric(Mode::Fraction, i, _) => {
                if len_frac > *i {
                    out.write_char(frac[*i as usize] as char)?;
                } else {
                    out.write_char(' ')?;
                }
            }
            Token::ExponentUpper => {
                if EXP {
                    out.write_char(disp_exp_upper)?;
                }
            }
            Token::ExponentLower => {
                if EXP {
                    out.write_char(disp_exp_lower)?;
                }
            }
            Token::SignExp => {
                if EXP {
                    debug_assert!(!used_exp_sign);
                    if raw_exp_sign.is_empty() && sym.positive_sym == ' ' {
                        // explicit sign in the exponent shows '+'.
                        out.write_char('+')?;
                    } else {
                        out.write_char(disp_exp_sign)?;
                    }
                    used_exp_sign = true;
                }
            }
            Token::PlusExp => {
                if EXP {
                    debug_assert!(!used_exp_sign);
                    if raw_exp_sign.is_empty() {
                        out.write_char('+')?;
                    } else {
                        out.write_char('-')?;
                    }
                    used_exp_sign = true;
                }
            }
            Token::Digit0(Mode::Exponent, i) => {
                if EXP {
                    if *i >= shift_exp_pos {
                        // left-shift exponent
                    } else if len_exp > *i {
                        out.write_char(exp[(len_exp - i - 1) as usize] as char)?;
                    } else {
                        out.write_char('0')?;
                    }
                    // append shifted digits as blank
                    if *i == 0 {
                        for _ in 0..shift_exp_n {
                            out.write_char(' ')?;
                        }
                    }
                }
            }
            Token::Digit(Mode::Exponent, i) => {
                if EXP {
                    if *i >= shift_exp_pos {
                        // left-shift exponent
                    } else if len_exp > *i {
                        out.write_char(exp[(len_exp - i - 1) as usize] as char)?;
                    } else {
                        out.write_char(' ')?;
                    }
                    // append shifted digits as blank
                    if *i == 0 {
                        for _ in 0..shift_exp_n {
                            out.write_char(' ')?;
                        }
                    }
                }
            }
            Token::Numeric(Mode::Exponent, i, can_be_sign) => {
                if EXP {
                    if *i >= shift_exp_pos {
                        // left-shift exponent
                    } else if len_exp > *i {
                        out.write_char(exp[(len_exp - i - 1) as usize] as char)?;
                    } else if *can_be_sign && max(len_exp, format.min_exp_sign) == *i {
                        debug_assert!(!used_exp_sign);
                        out.write_char(disp_exp_sign)?;
                        used_exp_sign = true;
                    } else {
                        out.write_char(' ')?;
                    }

                    // append shifted digits as blank
                    if *i == 0 {
                        for _ in 0..shift_exp_n {
                            out.write_char(' ')?;
                        }
                    }
                }
            }
            Token::Currency => {
                out.write_str(sym.currency_sym.as_str())?;
            }
            Token::Separator(v) => {
                out.write_char(*v)?;
            }
        }
    }

    if !used_sign && !raw_sign.is_empty() {
        return Err(NumberFmtError::FmtNoSign);
    }
    if !used_exp_sign && !raw_exp_sign.is_empty() {
        return Err(NumberFmtError::FmtNoExpSign);
    }

    Ok(())
}

fn split_num(value: &str) -> (&str, &str, &str, &str, &str) {
    // everything is ascii
    let bytes = value.as_bytes();
    let len = bytes.len();

    let idx_sep = memchr(b'.', bytes);
    let idx_exp = memchr(b'e', bytes);

    let digits_end = if let Some(idx_sep) = idx_sep {
        idx_sep
    } else if let Some(idx_exp) = idx_exp {
        idx_exp
    } else {
        len
    };

    let fraction_end = if let Some(idx_exp) = idx_exp {
        idx_exp
    } else {
        len
    };

    let (r_sign, r_digits) = if len > 0 && bytes[0] == b'-' {
        (0usize..1usize, 1usize..digits_end)
    } else {
        (0usize..0usize, 0usize..digits_end)
    };
    let r_fraction = if let Some(idx_sep) = idx_sep {
        idx_sep + 1..fraction_end
    } else {
        fraction_end..fraction_end
    };
    let (r_sign_exp, r_exp) = if let Some(idx_exp) = idx_exp {
        if idx_exp + 1 < len && bytes[idx_exp + 1] == b'-' {
            (idx_exp + 1..idx_exp + 2, idx_exp + 2..len)
        } else {
            (idx_exp + 1..idx_exp + 1, idx_exp + 1..len)
        }
    } else {
        (len..len, len..len)
    };

    (
        &value[r_sign],
        &value[r_digits],
        &value[r_fraction],
        &value[r_sign_exp],
        &value[r_exp],
    )
}

#[cfg(test)]
mod test {
    use crate::NumberFormat;
    use crate::fmt_to::map_num;

    #[test]
    fn special_1() {
        let fmt = NumberFormat::new("####").expect("x");
        let mut str = String::new();
        map_num::<_, false>("-.", &fmt, &mut str).expect("x");
        assert_eq!(str, "   -");
    }
}
