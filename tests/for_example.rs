use format_num_pattern as num;
use format_num_pattern::Locale::de_AT_euro;
use format_num_pattern::{NumberFormat, NumberSymbols};

#[test]
fn for_example() {
    // formats accordingly, uses POSIX symbols.
    let s = num::format(4561.2234, "###,##0.00").expect("works");
    assert_eq!(s, "  4561.22");

    // uses symbols
    let sym = NumberSymbols::monetary(de_AT_euro);
    let s = num::formats(4561.2234, "$ ###,##0.00", &sym).expect("works");
    assert_eq!(s.as_str(), "€   4\u{202f}561,22");

    // prepared format
    let sym = NumberSymbols::monetary(de_AT_euro);
    let m2 = NumberFormat::news("$ ###,##0.00", sym).expect("works");

    let s = m2.fmt(4561.2234).expect("works");
    assert_eq!(s.as_str(), "€   4\u{202f}561,22");

    // append to buf
    let mut buf = String::new();
    m2.fmt_to(4561.2234, &mut buf).expect("works");
    buf.push(';');
    m2.fmt_to(1729.2289, &mut buf).expect("works");
    assert_eq!(buf.as_str(), "€   4\u{202f}561,22;€   1\u{202f}729,23");

    // postfix fmt using the FormatNumber trait
    use format_num_pattern::DisplayNumber;
    assert_eq!(4561.2234f64.fmt(&m2).to_string(), "€   4\u{202f}561,22");
}
