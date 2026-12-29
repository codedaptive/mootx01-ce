// codechi:test zit
use convergence_kit::SyncValueBox;

use super::support::*;

// ── SyncValueBox timestamp decode (epoch seconds, closed at ±2^53) ──
//
// A `timestamp` payload is epoch seconds in -2^53 ..= 2^53 (9007199254740992).
// Decode judges the exact decimal value of the number text as written (SPEC
// B-5), never a float formed from it. The order is: the exponent (|e| > 127 is
// refused, even for a zero value), then whether the value is a whole number,
// then the bound. Each vector below is one test, named as the snake_case of its
// Swift twin. A refusal asserts that its group's message is contained in serde's
// error text. Encode refuses the same out-of-range values, nested in an Array too.

const NOT_INTEGER: &str = "timestamp seconds must be an integer";
const EXPONENT_OUT_OF_RANGE: &str = "timestamp seconds exponent out of range";

/// Generates one `#[test]` per decode vector. `accept` asserts the decoded
/// seconds. `refuse` asserts that the error text contains the group's message.
macro_rules! timestamp_vector {
    (accept $name:ident: $text:expr => $secs:expr) => {
        #[test]
        fn $name() {
            let text: String = ($text).to_string();
            let expected: i64 = $secs;
            let decoded = decode_timestamp(&text)
                .unwrap_or_else(|e| panic!("payload {text} must decode, got: {e}"));
            assert!(
                matches!(&decoded, SyncValueBox::Timestamp(t) if *t == expected),
                "payload {text}: expected Timestamp({expected}), got {decoded:?}"
            );
        }
    };
    (refuse $message:expr, $name:ident: $text:expr) => {
        #[test]
        fn $name() {
            let text: String = ($text).to_string();
            let err = decode_timestamp(&text)
                .expect_err(&format!("payload {text} must be refused at decode"));
            assert!(
                err.to_string().contains($message),
                "payload {text}: expected `{}`, got: {err}",
                $message
            );
        }
    };
}

timestamp_vector!(accept decode_accepts_plain_integer: "1000" => 1000);
timestamp_vector!(accept decode_accepts_zero_fraction: "1000.0" => 1000);
timestamp_vector!(accept decode_accepts_exponent_form: "1e3" => 1000);
timestamp_vector!(accept decode_accepts_upper_case_signed_exponent: "1E+3" => 1000);
timestamp_vector!(accept decode_accepts_scaled_mantissa: "10e2" => 1000);
timestamp_vector!(accept decode_accepts_negative_exponent_integral: "1000e-3" => 1);
timestamp_vector!(accept decode_accepts_leading_zero_exponent: "1e0000000000000000000003" => 1000);
timestamp_vector!(accept decode_accepts_long_zero_fraction: format!("1000.{}", "0".repeat(40)) => 1000);
timestamp_vector!(accept decode_accepts_ten_thousand_zero_fraction: format!("1.{}", "0".repeat(10_000)) => 1);
timestamp_vector!(accept decode_accepts_zero_with_long_padded_negative_exponent: format!("-0e-{}127", "0".repeat(10_000)) => 0);
timestamp_vector!(accept decode_accepts_negative_zero: "-0" => 0);
timestamp_vector!(accept decode_accepts_negative_zero_float: "-0.0" => 0);
timestamp_vector!(accept decode_accepts_zero_at_exponent_limit: "0e127" => 0);
timestamp_vector!(accept decode_accepts_upper_bound: "9007199254740992" => 9_007_199_254_740_992);
timestamp_vector!(accept decode_accepts_lower_bound: "-9007199254740992" => -9_007_199_254_740_992);
timestamp_vector!(accept decode_accepts_upper_bound_float_form: "9007199254740992.000" => 9_007_199_254_740_992);
timestamp_vector!(accept decode_accepts_upper_bound_exponent_form: "9.007199254740992e15" => 9_007_199_254_740_992);

timestamp_vector!(refuse NOT_INTEGER, decode_refuses_half_second: "1000.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_one_point_five: "1.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_negative_half: "-0.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_odd_half_above2p52: "4503599627370497.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_even_half_at2p52: "4503599627370496.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_half_above_upper_bound: "9007199254740992.5");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_exponent_fraction: "45035996273704965e-1");
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_tiny_fraction: "1000.0000000000000001");
// The text is `1000.` + 36 zeros + `1`: 37 fractional digits, as the vector table gives it.
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_forty_digit_fraction: format!("1000.{}1", "0".repeat(36)));
timestamp_vector!(refuse NOT_INTEGER, decode_refuses_fraction_at_exponent_limit: "1e-127");

timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_upper_bound_plus_one: "9007199254740993");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_lower_bound_minus_one: "-9007199254740993");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_upper_bound_plus_one_float_form: "9007199254740993.0");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_lower_bound_minus_one_float_form: "-9007199254740993.0");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_int64_max: "9223372036854775807");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_int64_min: "-9223372036854775808");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_below_int64_min: "-9223372036854775809");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_int64_max_float_form: "9223372036854775807.0");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses2p63: "9223372036854775808");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses2p64: "18446744073709551616");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_largest_double_below2p63: "9223372036854774784");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses1e19: "1e19");
timestamp_vector!(refuse OUT_OF_RANGE, decode_refuses_integral_at_exponent_limit: "1e127");

timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_zero_with_huge_exponent: "0e400");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_exponent_past_limit: "1e128");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_negative_exponent_past_limit: "1e-200");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses1e400: "1e400");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_zero_with_negative_exponent_past_limit: "0e-128");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_leading_zero_exponent_past_limit: "1e0000000000000000000128");
timestamp_vector!(refuse EXPONENT_OUT_OF_RANGE, decode_refuses_zero_with_unbounded_exponent_digits: format!("0e{}", "9".repeat(10_000)));

/// The payload may come before `kind` in the object. The rule is judged on the
/// whole object, so the order does not change the result.
#[test]
fn decode_accepts_payload_before_kind() {
    let decoded = serde_json::from_str::<SyncValueBox>(r#"{"payload":1e3,"kind":"timestamp"}"#)
        .unwrap_or_else(|e| panic!("payload before kind must decode, got: {e}"));
    assert!(
        matches!(&decoded, SyncValueBox::Timestamp(t) if *t == 1000),
        "expected Timestamp(1000), got {decoded:?}"
    );
}

/// The same exact-text rule applies when the payload comes before `kind`.
#[test]
fn decode_refuses_inexact_payload_before_kind() {
    let err = serde_json::from_str::<SyncValueBox>(r#"{"payload":4503599627370497.5,"kind":"timestamp"}"#)
        .expect_err("payload 4503599627370497.5 before kind must be refused at decode");
    assert!(
        err.to_string().contains(NOT_INTEGER),
        "expected `{NOT_INTEGER}`, got: {err}"
    );
}

/// A timestamp box nested in an `array` box takes the same rule as a top-level one.
#[test]
fn decode_judges_timestamp_nested_in_array() {
    let accepted = serde_json::from_str::<SyncValueBox>(
        r#"{"kind":"array","payload":[{"kind":"timestamp","payload":1e3}]}"#,
    )
    .unwrap_or_else(|e| panic!("nested 1e3 must decode, got: {e}"));
    match &accepted {
        SyncValueBox::Array(items) => assert!(
            matches!(items.as_slice(), [SyncValueBox::Timestamp(1000)]),
            "expected one Timestamp(1000), got {items:?}"
        ),
        other => panic!("expected an Array, got {other:?}"),
    }
    let err = serde_json::from_str::<SyncValueBox>(
        r#"{"kind":"array","payload":[{"kind":"timestamp","payload":1000.5}]}"#,
    )
    .expect_err("nested payload 1000.5 must be refused at decode");
    assert!(
        err.to_string().contains(NOT_INTEGER),
        "expected `{NOT_INTEGER}`, got: {err}"
    );
}

/// Pins that unicode-escaped `kind` and `payload` keys and an escaped `timestamp` tag are still judged.
#[test]
fn escaped_keys_and_kind_are_judged() {
    // The backslash is built at run time so no tool can decode the escapes in this source.
    let backslash = char::from(92u8);
    let kind_key = format!("{backslash}u006bind"); // "kind" with its k escaped
    let timestamp_tag = format!("{backslash}u0074imestamp"); // "timestamp" with its t escaped
    let payload_key = format!("{backslash}u0070ayload"); // "payload" with its p escaped
    for input in [
        format!(r#"{{"{kind_key}":"timestamp","payload":4503599627370497.5}}"#),
        format!(r#"{{"kind":"{timestamp_tag}","payload":4503599627370497.5}}"#),
        format!(r#"{{"kind":"timestamp","{payload_key}":4503599627370497.5}}"#),
    ] {
        let err = serde_json::from_str::<SyncValueBox>(&input)
            .expect_err("an escaped timestamp with payload 4503599627370497.5 must be refused at decode");
        assert!(
            err.to_string().contains(NOT_INTEGER),
            "expected `{NOT_INTEGER}` for {input}, got: {err}"
        );
    }
    let all_escaped = format!(r#"{{"{kind_key}":"{timestamp_tag}","{payload_key}":1e3}}"#);
    let decoded = serde_json::from_str::<SyncValueBox>(&all_escaped)
        .unwrap_or_else(|e| panic!("all-escaped payload 1e3 must decode, got: {e}"));
    assert!(
        matches!(&decoded, SyncValueBox::Timestamp(t) if *t == 1000),
        "expected Timestamp(1000), got {decoded:?}"
    );
}

/// Pins the text serde's decoder produces for an unknown tag. The exact-text rule
/// must not move the column the error is reported at.
#[test]
fn unknown_kind_error_text_is_unchanged() {
    let err = serde_json::from_str::<SyncValueBox>(r#"{"kind":"bogus","payload":1}"#)
        .expect_err("an unknown kind must be refused at decode");
    assert_eq!(
        err.to_string(),
        "unknown variant `bogus`, expected one of `null`, `bool`, `int`, `bitmap`, \
         `float`, `text`, `blob`, `uuid`, `timestamp`, `json`, `hlc`, `fingerprint`, \
         `array` at line 1 column 15"
    );
}

/// Pins the text serde's decoder produces when `kind` is absent. The exact-text
/// rule must not move the column the error is reported at.
#[test]
fn missing_kind_error_text_is_unchanged() {
    let err = serde_json::from_str::<SyncValueBox>(r#"{"payload":1}"#)
        .expect_err("a box without kind must be refused at decode");
    assert_eq!(err.to_string(), "missing field `kind` at line 1 column 13");
}

#[test]
fn encode_accepts_the_boundary() {
    let vectors: [(i64, &str); 3] = [
        (9_007_199_254_740_992, "9007199254740992"),
        (-9_007_199_254_740_992, "-9007199254740992"),
        (1000, "1000"),
    ];
    for (secs, digits) in vectors {
        let json = serde_json::to_string(&SyncValueBox::Timestamp(secs))
            .unwrap_or_else(|e| panic!("Timestamp({secs}) must encode, got: {e}"));
        assert_eq!(json, format!(r#"{{"kind":"timestamp","payload":{digits}}}"#));
    }
}

#[test]
fn encode_refuses_out_of_range() {
    // The Array case checks that the guard reaches values nested in an array.
    let refused = [
        SyncValueBox::Timestamp(9_007_199_254_740_993),
        SyncValueBox::Timestamp(-9_007_199_254_740_993),
        SyncValueBox::Timestamp(i64::MAX),
        SyncValueBox::Timestamp(i64::MIN),
        SyncValueBox::Timestamp(9_223_372_036_854_774_784),
        SyncValueBox::Array(vec![SyncValueBox::Timestamp(9_007_199_254_740_993)]),
    ];
    for value in refused {
        let err = serde_json::to_string(&value)
            .expect_err(&format!("{value:?} must be refused at encode"));
        assert!(
            err.to_string().contains("timestamp seconds out of range"),
            "{value:?}: expected the out-of-range message, got: {err}"
        );
    }
}
