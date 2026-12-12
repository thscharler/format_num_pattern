use format_num_pattern as number;
use format_num_pattern::{DisplayNumber, NumberFmtError, NumberFormat, NumberSymbols};
use pure_rust_locales::Locale;
use std::fmt;

#[test]
fn test_extra() -> Result<(), fmt::Error> {
    assert_eq!(
        number::format(1234, "#\\-#\\-#\\-#\\-#\\-#"),
        Ok(" - -1-2-3-4".to_string())
    );
    Ok(())
}

#[test]
fn test_fail() {
    assert_eq!(
        NumberFormat::new("##0.00.00"),
        Err(NumberFmtError::ParseInvalidDecimalSep)
    );
    assert_eq!(
        NumberFormat::new("##0e00e00"),
        Err(NumberFmtError::ParseInvalidExp)
    );
}

#[test]
fn test_exp() -> Result<(), fmt::Error> {
    assert_eq!(
        number::format(1.234e14, "###,###,###,###,###e###"),
        Ok("              1e14 ".to_string())
    );

    let fmt = NumberFormat::new("###e##00").unwrap();
    assert_eq!(fmt.fmt(1), Ok("  1e00  ".to_string()));
    assert_eq!(fmt.fmt(1e1), Ok("  1e01  ".to_string()));
    assert_eq!(fmt.fmt(1e-1), Ok("  1e-01 ".to_string()));
    assert_eq!(fmt.fmt(1e12), Ok("  1e12  ".to_string()));
    assert_eq!(fmt.fmt(1e-12), Ok("  1e-12 ".to_string()));

    let fmt = NumberFormat::new("###e###0").unwrap();
    assert_eq!(fmt.fmt(1), Ok("  1e0   ".to_string()));
    assert_eq!(fmt.fmt(1e1), Ok("  1e1   ".to_string()));
    assert_eq!(fmt.fmt(1e-1), Ok("  1e-1  ".to_string()));
    assert_eq!(fmt.fmt(1e12), Ok("  1e12  ".to_string()));
    assert_eq!(fmt.fmt(1e-12), Ok("  1e-12 ".to_string()));

    let fmt = NumberFormat::new("###e####").unwrap();
    assert_eq!(fmt.fmt(1), Ok("  1e0   ".to_string()));
    assert_eq!(fmt.fmt(1e1), Ok("  1e1   ".to_string()));
    assert_eq!(fmt.fmt(1e-1), Ok("  1e-1  ".to_string()));
    assert_eq!(fmt.fmt(1e12), Ok("  1e12  ".to_string()));
    assert_eq!(fmt.fmt(1e-12), Ok("  1e-12 ".to_string()));

    let fmt = NumberFormat::new("###e##").unwrap();
    assert_eq!(fmt.fmt(1), Ok("  1e0 ".to_string()));
    assert_eq!(fmt.fmt(1e1), Ok("  1e1 ".to_string()));
    assert_eq!(fmt.fmt(1e-1), Ok("  1e-1".to_string()));
    assert_eq!(fmt.fmt(1e12), Ok("  1e12".to_string()));
    assert_eq!(fmt.fmt(1e-12), Err(NumberFmtError::FmtLenExp));
    Ok(())
}

#[test]
fn test_grouping() {
    assert_eq!(number::format(-123, "##,###"), Ok(" -123".to_string()));
    assert_eq!(number::format(-1234, "##,###"), Ok("-1234".to_string()));
}

#[test]
fn test_sign() {
    let fmt = NumberFormat::new("####").expect("x");
    let mut str = String::new();
    number::core::map_num::<_, false>("-.", &fmt, fmt.sym(), &mut str).expect("x");
    assert_eq!(str, "   -");

    assert_eq!(number::format(-1, "####"), Ok("  -1".to_string()));
    assert_eq!(number::format(-1, "###0"), Ok("  -1".to_string()));
    assert_eq!(number::format(-1, "##00"), Ok(" -01".to_string()));
    assert_eq!(number::format(-1, "#000"), Ok("-001".to_string()));
}

#[test]
fn test_format() {
    assert_eq!(number::format(1234, "#####"), Ok(" 1234".to_string()));
    assert_eq!(number::format(1234, "####0.00"), Ok(" 1234.00".to_string()));
    assert_eq!(number::format(1234, "###00.##"), Ok(" 1234   ".to_string()));
    assert_eq!(
        number::format(1234, "#####e###"),
        Ok("    1e3  ".to_string())
    );
    assert_eq!(
        number::format(1.234e14, "###,###,###,###,###e###"),
        Ok("              1e14 ".to_string())
    );
    assert_eq!(
        number::format(1.234e-14, "###,###,###,###,###.##################e###"),
        Ok("              1.233999999999999936e-14".to_string())
    );
    assert_eq!(number::format(1234, "-####"), Ok(" 1234".to_string()));
    assert_eq!(number::format(-1234, "#####"), Ok("-1234".to_string()));
    assert_eq!(number::format(-1234, "####-"), Ok("1234-".to_string()));
    assert_eq!(number::format(-1234, "#####-"), Ok(" 1234-".to_string()));
    assert_eq!(number::format(-1, "###00"), Ok("  -01".to_string()));
}

#[test]
fn test_fmt() {
    assert_eq!(
        format!("{}", 32.format("####", &NumberSymbols::new()).expect("x")).to_string(),
        "  32"
    );
    assert_eq!(
        format!(
            "{}",
            32.23f64
                .format("0000.00", &NumberSymbols::new())
                .expect("x")
        )
        .to_string(),
        "0032.23"
    );
    assert_eq!(
        format!(
            "{}",
            32.23f64
                .format("0000.00e-000", &NumberSymbols::new())
                .expect("x")
        )
        .to_string(),
        "0003.22e+001"
    );
    assert_eq!(
        format!(
            "{}",
            32.23f64
                .format("###0.00e###", &NumberSymbols::new())
                .expect("x")
        )
        .to_string(),
        "   3.22e1  "
    );
    assert_eq!(
        format!(
            "{}",
            0.003223f64
                .format("###0.00e###", &NumberSymbols::new())
                .expect("x")
        )
        .to_string(),
        "   3.22e-3 "
    );
}

#[test]
fn test_parse() {
    assert_eq!(
        number::parse_sym::<f32>("111", &Default::default()),
        Ok(111f32)
    );

    let f = NumberFormat::new("####-").expect("format");
    assert_eq!(number::parse_fmt::<f32>("   1-", &f), Ok(-1f32));
}

#[test]
fn test_currency() {
    let sym = NumberSymbols {
        decimal_sep: ',',
        decimal_grp: Some('.'),
        currency_sym: "€".into(),
        ..Default::default()
    };

    let sym2 = NumberSymbols {
        decimal_sep: ',',
        decimal_grp: Some('.'),
        currency_sym: "Rub".into(),
        ..Default::default()
    };

    assert_eq!(
        number::formats(112, "$ ###0", &sym),
        Ok("€  112".to_string())
    );
    assert_eq!(
        number::formats(112, "$ ###0", &sym2),
        Ok("Rub  112".to_string())
    );

    let fmt = NumberFormat::news("$ ###0", sym).expect("x");
    assert_eq!(number::parse_fmt("€  112", &fmt), Ok(112));
    let fmt2 = NumberFormat::news("$ ###0", sym2).expect("x");
    assert_eq!(number::parse_fmt("Rub  112", &fmt2), Ok(112));

    assert_eq!(
        number::parse_fmt::<u32>("Ru  112", &fmt2),
        Err(NumberFmtError::ParseInvalidCurrency)
    );
    assert_eq!(
        number::parse_fmt::<u32>("Ru", &fmt2),
        Err(NumberFmtError::ParseInvalidCurrency)
    );
}

#[test]
fn test_length() {
    let sym = NumberSymbols::monetary(Locale::de_AT);

    assert!(number::parse_format::<f32>("1234", "###", &sym).is_err());
    assert!(number::parse_format::<f32>("1234", "####", &sym).is_ok());
    assert!(number::parse_format::<f32>("1234", "#####", &sym).is_err());
}

#[test]
fn test_currency_empty() {
    let sym = NumberSymbols::monetary(Locale::POSIX);

    let s = number::formats(1, "##$", &sym).expect("fine");
    let m = number::parse_format::<u16>(&s, "##$", &sym).expect("fine");
    assert_eq!(m, 1);

    let s = number::formats(1, "\\!\\!##$\\!\\!", &sym).expect("fine");
    let m = number::parse_format::<u16>(&s, "\\!\\!##$\\!\\!", &sym).expect("fine");
    assert_eq!(m, 1);

    let s = number::formats(1, "$##", &sym).expect("fine");
    let m = number::parse_format::<u16>(&s, "$##", &sym).expect("fine");
    assert_eq!(m, 1);
}

#[test]
fn test_plus() {
    let sym = NumberSymbols::monetary(Locale::POSIX);

    assert_eq!(number::formats(-1, "+0", &sym).expect("fine"), "-1");
    assert_eq!(number::formats(1, "+0", &sym).expect("fine"), "+1");
}

#[test]
fn test_terminal_esc() {
    let sym = NumberSymbols::monetary(Locale::POSIX);

    assert_eq!(
        number::formats(-1, "0\\", &sym),
        Err(NumberFmtError::FmtEsc)
    );
}

#[test]
fn test_group() {
    let sym = NumberSymbols::monetary(Locale::POSIX);

    assert_eq!(number::formats(1, "##,###", &sym).expect("fine"), "    1");
    assert_eq!(number::formats(123, "##,###", &sym).expect("fine"), "  123");
    assert_eq!(
        number::formats(1234, "##,###", &sym).expect("fine"),
        " 1234"
    );

    assert_eq!(number::formats(-1, "##,###", &sym).expect("fine"), "   -1");
    assert_eq!(number::formats(-12, "##,###", &sym).expect("fine"), "  -12");
    assert_eq!(
        number::formats(-123, "##,###", &sym).expect("fine"),
        " -123"
    );
    assert_eq!(
        number::formats(-1234, "##,###", &sym).expect("fine"),
        "-1234"
    );
}

#[test]
fn test_pattern() {
    let sym = NumberSymbols::monetary(Locale::POSIX);

    let f0 = NumberFormat::new("##,###").expect("fine");
    assert_eq!(f0.fmt(12345).expect("fine"), "12345");
    let f1 = NumberFormat::news("##,###", sym).expect("fine");
    assert_eq!(f1.fmt(12345).expect("fine"), "12345");

    assert_eq!(
        NumberFormat::news("+-##", sym),
        Err(NumberFmtError::ParseInvalidSign)
    );
}
