# 1.0.0

* deprecate: fmt() and fmt_to(), those hide errors.

* fix: fail on mismatch of parsed string-len and pattern.
* fix: assert the maximum string len for CurrencySym.
* fix: use POSIX locale as default, fixed bugs with
  an empty money symbol and with an empty grouping symbol
* fix: Change internal indexes to u8 and limit input string
  and pattern to < 256.
* fix: NumberFmtError should be non_exhaustive.
* fix: terminal '\\' should err.
* fix: terminal ',' with POSIX should be fine.

* refactor: make NumberFormat::new() non const.
* refactor: core::format_to() should always use the symbols from the NumberFormat.

# 0.9.7

* fix fmt_u_str()  @&/()=?

# 0.9.6

* feat: add fmt_u_str() which uses in internal buffer.

# 0.9.5

* fix #1: clean_num failed miserably on 0.01 and 0.00

# 0.9.4

* fix: space in fraction produced an error

# 0.9.3

* make rust_decimal optional

# 0.9.2

* Wrong repository in Cargo.toml

# 0.9.1

* Rename trait FormatNumber to DisplayNumber. Avoid confusion with
  NumberFormat.

# 0.9.0

Initial release. 