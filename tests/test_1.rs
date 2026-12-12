use format_num_pattern::{NumberFormat, NumberSymbols, parse_sym};
use pure_rust_locales::Locale;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

#[test]
fn test_parse_zero_amount() {
    assert_eq!("0.00".parse::<Decimal>().expect("fine"), dec!(0));
    assert_eq!(
        parse_sym::<Decimal>("0.00", &NumberSymbols::monetary(Locale::POSIX)).expect("fine"),
        dec!(0)
    );
    assert_eq!(
        parse_sym::<Decimal>("0.01", &NumberSymbols::monetary(Locale::POSIX)).expect("fine"),
        dec!(0.01)
    );
    assert_eq!(
        parse_sym::<Decimal>("0.00", &NumberSymbols::monetary(Locale::POSIX)).expect("fine"),
        dec!(0)
    );
    assert_eq!(
        parse_sym::<f32>("000000001.01", &NumberSymbols::monetary(Locale::POSIX)).expect("fine"),
        1.01f32
    );
}
