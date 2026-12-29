// codechi:test zut
//! Keying literal gate for `raw_key_literal` (request shard-keyhex).
//!
//! `raw_key_literal` turns a key's hex text into the `x'<hex>'` literal that a
//! keying PRAGMA carries, wrapped in double quotes. It accepts exactly 64 ASCII
//! hex digits, in either case, and refuses everything else with the keying
//! error `open_raw` gives for a wrong-length key. The refusal never echoes the
//! input. A quote, space or NUL in the input would end the `x'...'` literal
//! early, so the rule is strict: only hex digits may reach the PRAGMA.
//!
//! Each vector is its own test, so a failure names the input that broke the
//! rule. Every test is pure: no file, no connection, no temp directory.

use super::*;

/// The 64-digit lowercase hex every refusal vector is cut from. Each refusal
/// differs from this valid key by one specific defect, so a failure points at
/// that defect and nothing else.
fn hex64() -> String {
    "0123456789abcdef".repeat(4)
}

/// The exact refusal `raw_key_literal` returns for key text that is not 64 ASCII
/// hex digits. Built directly, as `open_raw_key_tests.rs` builds its refusal, so
/// the expected value does not depend on the `sqlite_error` helper.
fn keying_refusal() -> MigrationError {
    MigrationError::Sqlite {
        step: "keying".into(),
        detail: "the key is not a 32-byte raw key".into(),
    }
}

/// Asserts that `raw_key_literal(input)` refuses with the keying error. When the
/// input is non-empty, neither the Display nor the Debug text of the refusal may
/// contain the input, so a refused key never reaches a log or an error message.
/// An empty input is a substring of every string, so the echo check is skipped
/// for it and only the error itself is compared.
fn assert_refused(input: &str, label: &str) {
    match raw_key_literal(input) {
        Ok(literal) => panic!("{label}: must be refused, but raw_key_literal returned {literal}"),
        Err(e) => {
            assert_eq!(e, keying_refusal(), "{label}");
            if !input.is_empty() {
                let display = e.to_string();
                assert!(
                    !display.contains(input),
                    "{label}: the input is echoed in Display: {display}"
                );
                let debug = format!("{e:?}");
                assert!(
                    !debug.contains(input),
                    "{label}: the input is echoed in Debug: {debug}"
                );
            }
        }
    }
}

/// Lowercase 64-digit hex comes back as the `x'...'` literal, double quotes
/// included, with the digits unchanged. This is the shape the keying PRAGMA reads
/// as a raw 32-byte key.
#[test]
fn lowercase_64_hex_yields_the_quoted_literal() {
    let key = hex64();
    assert_eq!(raw_key_literal(&key), Ok(format!("\"x'{key}'\"")));
}

/// Uppercase hex is accepted, and the digits are carried unchanged. The literal
/// is not lowercased, so a caller that passes uppercase gets uppercase back.
#[test]
fn uppercase_64_hex_yields_the_literal_with_uppercase_digits() {
    let key = "0123456789ABCDEF".repeat(4);
    assert_eq!(raw_key_literal(&key), Ok(format!("\"x'{key}'\"")));
}

/// The output of `key_hex` for a 32-byte key is a valid input. Its literal is
/// written out as `ab` repeated 32 times, not computed from `key_hex` again, so
/// the expected value does not depend on the function under test's helper.
#[test]
fn key_hex_of_a_32_byte_key_yields_its_quoted_literal() {
    let key = key_hex(&[0xABu8; 32]);
    assert_eq!(raw_key_literal(&key), Ok(format!("\"x'{}'\"", "ab".repeat(32))));
}

/// The empty string has no digits. It is not a 32-byte key, so it is refused.
#[test]
fn refuses_the_empty_string() {
    assert_refused("", "empty");
}

/// 63 hex digits is one digit short of 64, which is 31.5 bytes: not a whole
/// 32-byte key.
#[test]
fn refuses_63_hex_digits() {
    let h = hex64();
    assert_refused(&h[..63], "63 hex digits");
}

/// 65 hex digits is one digit over 64. The extra digit is `0`, the same vector
/// the Swift port uses.
#[test]
fn refuses_65_hex_digits() {
    let input = format!("{}0", hex64());
    assert_refused(&input, "65 hex digits");
}

/// 64 characters, all `g`: the right length, but `g` is not a hex digit.
#[test]
fn refuses_64_non_hex_g_characters() {
    assert_refused(&"g".repeat(64), "64 g characters");
}

/// 63 hex digits then a single quote: 64 bytes, but the quote would end the
/// `x'...'` literal early and is not a hex digit.
#[test]
fn refuses_63_hex_digits_then_a_single_quote() {
    let h = hex64();
    let input = format!("{}'", &h[..63]);
    assert_refused(&input, "63 hex digits then a single quote");
}

/// 62 hex digits then a single quote and a double quote: 64 bytes, with both
/// quote characters that would close the literal and the PRAGMA string.
#[test]
fn refuses_62_hex_digits_then_a_single_and_a_double_quote() {
    let h = hex64();
    let input = format!("{}'\"", &h[..62]);
    assert_refused(&input, "62 hex digits then a single and a double quote");
}

/// Fullwidth digit zero (U+FF10) 64 times. It looks like a digit but is not
/// ASCII. Each one is 3 bytes in UTF-8, so the byte count is wrong as well.
#[test]
fn refuses_64_fullwidth_digit_zeros() {
    assert_refused(&"\u{FF10}".repeat(64), "64 fullwidth digit zeros");
}

/// `0` followed by a combining acute accent (U+0301), 32 times. There are 32
/// base digits, but the combining marks are not hex digits.
#[test]
fn refuses_zero_with_combining_acute_repeated_32_times() {
    assert_refused(&"0\u{0301}".repeat(32), "0 with combining acute, 32 times");
}

/// 64 hex digits with the first replaced by the Arabic-Indic digit zero (U+0660).
/// The text has 64 characters, one of them non-ASCII, so it fails the ASCII hex
/// check. It is 65 bytes, so the byte count fails as well.
#[test]
fn refuses_64_hex_digits_with_one_arabic_indic_digit_zero() {
    let h = hex64();
    let input = format!("\u{0660}{}", &h[1..]);
    assert_refused(&input, "64 characters with one U+0660");
}

/// 63 hex digits then a space: 64 bytes, one of them a space, which is not a hex
/// digit.
#[test]
fn refuses_63_hex_digits_then_a_space() {
    let h = hex64();
    let input = format!("{} ", &h[..63]);
    assert_refused(&input, "63 hex digits then a space");
}

/// 63 hex digits then a NUL byte. SQLite stops reading a statement at NUL, so the
/// NUL would cut the literal short. The rule refuses it outright.
#[test]
fn refuses_63_hex_digits_then_a_nul() {
    let h = hex64();
    let input = format!("{}\0", &h[..63]);
    assert_refused(&input, "63 hex digits then a NUL");
}
