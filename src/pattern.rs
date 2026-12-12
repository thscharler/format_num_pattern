use crate::{NumberFmtError, NumberFormat, NumberSymbols};

/// Number mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mode {
    Integer,
    Fraction,
    Exponent,
}

/// Tokens for the format.
///
/// Digit0, Digit, Numeric, NumericOpt, GroupingSep hold an digit-index.
/// Depending on mode that's the index into the integer, fraction or exponent part of
/// the number.
///
/// Numeric has an extra flag, to mark if a sign at this position is possible.
/// Next to a grouping separator there can be no sign, it will be at the position
/// of the grouping separator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Token {
    /// Mask char "0". Digit or 0
    Digit0(Mode, u8),
    /// Mask char "9". Digit or space
    Digit(Mode, u8),
    /// Mask char "#". Digit or sign or space
    Numeric(Mode, u8, bool),
    /// Mask char "-". Integer sign.
    SignInt,
    /// Mask char "+". Integer sign.
    PlusInt,
    /// Mask char ".". Decimal separator.
    DecimalSep,
    /// Mask char ":". Decimal separator, always displayed.
    DecimalSepAlways,
    /// Mask char ",". Grouping separator.
    GroupingSep(u8, bool),
    /// Mask char "E". Exponent separator.
    ExponentUpper,
    /// Mask char "e". Exponent separator.
    ExponentLower,
    /// Mask char "-". Exponent sign.
    SignExp,
    /// Mask char "+". Exponent sign.
    PlusExp,
    /// Mask char "$". Currency. Variable length.
    Currency,
    /// Other separator char to output literally. May be escaped with '\\'.
    Separator(char),
}

pub(crate) fn parse_pattern(
    pattern: &str,
    sym: NumberSymbols,
) -> Result<NumberFormat, NumberFmtError> {
    let mut esc = false;
    let mut mode = Mode::Integer;

    let mut tok = Vec::new();

    for m in pattern.chars() {
        let mask = if esc {
            esc = false;
            Token::Separator(m)
        } else {
            match m {
                '0' => Token::Digit0(mode, 0),
                '9' => Token::Digit(mode, 0),
                '#' => Token::Numeric(mode, 0, false),
                '.' => {
                    if matches!(mode, Mode::Fraction | Mode::Exponent) {
                        return Err(NumberFmtError::ParseInvalidDecimalSep);
                    }
                    mode = Mode::Fraction;
                    Token::DecimalSep
                }
                ':' => {
                    if matches!(mode, Mode::Fraction | Mode::Exponent) {
                        return Err(NumberFmtError::ParseInvalidDecimalSep);
                    }
                    mode = Mode::Fraction;
                    Token::DecimalSepAlways
                }
                ',' => Token::GroupingSep(0, false),
                '-' => {
                    if mode == Mode::Integer {
                        Token::SignInt
                    } else if mode == Mode::Exponent {
                        Token::SignExp
                    } else {
                        return Err(NumberFmtError::ParseInvalidSign);
                    }
                }
                '+' => {
                    if mode == Mode::Integer {
                        Token::PlusInt
                    } else if mode == Mode::Exponent {
                        Token::PlusExp
                    } else {
                        return Err(NumberFmtError::ParseInvalidSign);
                    }
                }
                'e' => {
                    if mode == Mode::Exponent {
                        return Err(NumberFmtError::ParseInvalidExp);
                    }
                    mode = Mode::Exponent;
                    Token::ExponentLower
                }
                'E' => {
                    if mode == Mode::Exponent {
                        return Err(NumberFmtError::ParseInvalidExp);
                    }
                    mode = Mode::Exponent;
                    Token::ExponentUpper
                }
                '$' => Token::Currency,
                '\\' => {
                    esc = true;
                    continue;
                }
                ' ' => Token::Separator(' '),
                c if c.is_ascii() => return Err(NumberFmtError::ParseUnescaped),
                c => Token::Separator(c),
            }
        };
        tok.push(mask);
    }

    if esc {
        return Err(NumberFmtError::FmtEsc);
    }

    let mut has_exp = false;
    let mut has_exp_0 = false;
    let mut has_dec_sep = false;
    let mut has_frac_0 = false;
    let mut has_int_sign = false;
    let mut min_int_sign = 0u8;
    let mut has_exp_sign = false;
    let mut min_exp_sign = 0u8;
    let mut len_frac = 0u8;
    let mut len_int = 0u8;
    let mut len_exp = 0u8;
    let mut idx_frac = 0u8;

    for t in tok.iter_mut() {
        match t {
            Token::DecimalSep | Token::DecimalSepAlways => {
                if has_dec_sep {
                    return Err(NumberFmtError::ParseInvalidDecimalSep);
                }
                has_dec_sep = true;
            }
            Token::Digit0(Mode::Fraction, x) => {
                has_frac_0 = true;
                len_frac = len_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
                *x = idx_frac;
                idx_frac = idx_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
            }
            Token::Digit(Mode::Fraction, x) => {
                len_frac = len_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
                *x = idx_frac;
                idx_frac = idx_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
            }
            Token::Numeric(Mode::Fraction, x, sign) => {
                len_frac = len_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
                *x = idx_frac;
                *sign = false;
                idx_frac = idx_frac
                    .checked_add(1u8)
                    .ok_or(NumberFmtError::FmtLenFrac)?;
            }

            Token::ExponentLower | Token::ExponentUpper => {
                if has_exp {
                    return Err(NumberFmtError::ParseInvalidExp);
                }
                has_exp = true;
            }

            Token::SignInt => {
                if has_int_sign {
                    return Err(NumberFmtError::ParseInvalidSign);
                }
                has_int_sign = true;
            }
            Token::PlusInt => {
                if has_int_sign {
                    return Err(NumberFmtError::ParseInvalidSign);
                }
                has_int_sign = true;
            }
            Token::SignExp => {
                if has_exp_sign {
                    return Err(NumberFmtError::ParseInvalidExpSign);
                }
                has_exp_sign = true;
            }
            Token::PlusExp => {
                if has_exp_sign {
                    return Err(NumberFmtError::ParseInvalidExpSign);
                }
                has_exp_sign = true;
            }

            _ => {}
        }
    }
    let mut idx_int = 0u8;
    let mut idx_exp = 0u8;
    let mut was_grp = false;
    for t in tok.iter_mut().rev() {
        match t {
            Token::Digit0(Mode::Integer, x) => {
                len_int = len_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
                min_int_sign = idx_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
                *x = idx_int;
                idx_int = idx_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
            }
            Token::Digit(Mode::Integer, x) => {
                len_int = len_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
                min_int_sign = idx_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
                *x = idx_int;
                idx_int = idx_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
            }
            Token::Numeric(Mode::Integer, x, sign) => {
                len_int = len_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
                *x = idx_int;
                *sign = !has_int_sign && (sym.decimal_grp.is_none() || !was_grp);
                idx_int = idx_int.checked_add(1u8).ok_or(NumberFmtError::FmtLenInt)?;
            }

            Token::GroupingSep(x, sign) => {
                *sign = !has_int_sign;
                *x = idx_int;
            }

            Token::Digit0(Mode::Exponent, x) => {
                len_exp = len_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
                has_exp_0 = true;
                min_exp_sign = idx_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
                *x = idx_exp;
                idx_exp = idx_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
            }
            Token::Digit(Mode::Exponent, x) => {
                len_exp = len_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
                min_exp_sign = idx_exp;
                *x = idx_exp;
                idx_exp = idx_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
            }
            Token::Numeric(Mode::Exponent, x, sign) => {
                len_exp = len_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
                *x = idx_exp;
                *sign = !has_exp_sign;
                idx_exp = idx_exp.checked_add(1u8).ok_or(NumberFmtError::FmtLenExp)?;
            }

            _ => {}
        }

        was_grp = matches!(t, Token::GroupingSep(_, _));
    }

    Ok(NumberFormat {
        min_int_sign,
        len_int,
        min_exp_sign,
        has_exp,
        len_exp,
        has_exp_0,
        has_frac_0,
        len_frac,
        tok,
        sym,
    })
}
