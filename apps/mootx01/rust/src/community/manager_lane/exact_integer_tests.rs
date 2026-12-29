// codechi:test zut
use super::exact_integer;
use serde_json::{json, Value};

#[test]
fn integers_and_whole_doubles_are_integers() {
    assert_eq!(exact_integer(&json!(1)), Some(1));
    assert_eq!(exact_integer(&json!(-7)), Some(-7));
    assert_eq!(exact_integer(&json!(600000)), Some(600_000));
    assert_eq!(exact_integer(&serde_json::from_str::<Value>("1.0").unwrap()), Some(1));
    assert_eq!(exact_integer(&serde_json::from_str::<Value>("4096e0").unwrap()), Some(4096));
    assert_eq!(exact_integer(&serde_json::from_str::<Value>("-9223372036854775808.0").unwrap()), Some(i64::MIN));
}

#[test]
fn fractions_out_of_range_and_non_numbers_are_none() {
    for text in ["1.5", "1e100", "9223372036854775808", "18446744073709551615", "9223372036854775808.0", "\"1\"", "true", "null", "[1]"] {
        assert_eq!(exact_integer(&serde_json::from_str::<Value>(text).unwrap()), None, "{text}");
    }
}
