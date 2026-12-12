# 1.0.2

* feat: add BufferedFormat with an internal buffer producing &str.

# 1.0.1

* fix: make map_num public

# 1.0.0

* refactor: remove pointless functions
    * fmt_u_str()
    * format_to()
    * formats_to()
    * fmt()

* refactor: make NumberFormat::new() non const, can't do a
  const NumberFormat anyway.

* refactor: limit the output string to about 256 bytes.
  this limits the output index for digits and allows u8
  for a lot of things.
* refactor: removed all the extension traits. mostly pointless fluff.

* refactor: fmt_to() reports an error now.

* fix: fail on mismatch of parsed string-len and pattern.
* fix: assert the maximum string len for CurrencySym.
* fix: use POSIX locale as default, fixed bugs with
  an empty money symbol and with an empty grouping symbol
* fix: a terminal '\' in a pattern is an error.
* fix: terminal ',' with POSIX should be fine.

* fix: NumberFmtError should be non_exhaustive.
* fix: Display mismatch.

* refactor: remove all double passing of symbols once
  as part of the NumberFormat and one extra.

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