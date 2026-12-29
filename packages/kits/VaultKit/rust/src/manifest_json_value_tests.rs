// codechi:test zit
use crate::{VaultExportManifest, VaultKitError};
use std::collections::BTreeMap;

fn adapter_error(input: &str, expected: &str) {
    match VaultExportManifest::decode(input.as_bytes()) {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, expected),
        other => panic!("expected AdapterError for {input}, got {other:?}"),
    }
}

#[test]
fn unknown_numbers_preserve_source_text_through_decode_and_merge() {
    let input = r#"{"version":2,"exportedAt":"old","noteCount":1,"files":{"a":{"sha256":"x","extra":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]}}},"future":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]}}"#;
    let encoded = r#"{"exportedAt":"old","files":{"a":{"extra":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]},"sha256":"x"}},"future":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]},"noteCount":1,"version":2}"#;
    let merged = r#"{"exportedAt":"1970-01-01T00:00:00Z","files":{"a":{"extra":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]},"sha256":"x"}},"future":{"n":[9007199254740993,123456789012345678901234567890,7.0,1e2,-0]},"noteCount":1,"version":2}"#;
    let manifest = VaultExportManifest::decode(input.as_bytes()).unwrap();
    assert_eq!(manifest.encoded(), encoded.as_bytes());
    assert_eq!(manifest.merging(&BTreeMap::new(), 0).encoded(), merged.as_bytes());
}

#[test]
fn integer_known_fields_accept_integral_decimal_and_write_integers() {
    let input = r#"{"version":2.0,"exportedAt":"x","noteCount":0.0,"files":{}}"#;
    let manifest = VaultExportManifest::decode(input.as_bytes()).unwrap();
    assert_eq!(manifest.version, Some(2));
    assert_eq!(manifest.note_count, 0);
    assert_eq!(manifest.encoded(), br#"{"exportedAt":"x","files":{},"noteCount":0,"version":2}"#);

    let input = r#"{"version":2.0,"exportedAt":"old","noteCount":1e0,"files":{"a.md":{"sha256":"abc"}}}"#;
    let manifest = VaultExportManifest::decode(input.as_bytes()).unwrap();
    assert_eq!(manifest.version, Some(2));
    assert_eq!(manifest.note_count, 1);
    assert_eq!(manifest.encoded(), br#"{"exportedAt":"old","files":{"a.md":{"sha256":"abc"}},"noteCount":1,"version":2}"#);
}

#[test]
fn non_integer_known_fields_are_typed_errors() {
    adapter_error(r#"{"version":2.5,"exportedAt":"x","noteCount":0,"files":{}}"#, "The export manifest's version is not an integer");
    adapter_error(r#"{"version":2,"exportedAt":"x","noteCount":2.5,"files":{}}"#, "The export manifest's noteCount is not an integer");
}

#[test]
fn first_duplicate_key_wins() {
    let input = r#"{"version":1,"version":2,"exportedAt":"x","noteCount":0,"files":{}}"#;
    let manifest = VaultExportManifest::decode(input.as_bytes()).unwrap();
    assert_eq!(manifest.version, Some(1));
    assert_eq!(manifest.encoded(), br#"{"exportedAt":"x","files":{},"noteCount":0,"version":1}"#);
}

#[test]
fn trailing_comma_is_invalid_json() {
    adapter_error(r#"{"version":2,"exportedAt":"x","noteCount":0,"files":{},}"#, "The export manifest is not valid JSON");
}

#[test]
fn invalid_number_syntax_is_invalid_json() {
    for input in [
        r#"{"version":2,"exportedAt":"x","noteCount":0,"files":{},"n":01}"#,
        r#"{"version":2,"exportedAt":"x","noteCount":0,"files":{},"n":1.e5}"#,
    ] {
        adapter_error(input, "The export manifest is not valid JSON");
    }
}

#[test]
fn nested_unknown_values_sort_utf8_keys_and_compact() {
    let input = r#"{ "version":2, "exportedAt":"x", "noteCount":0, "files":{}, "future": { "é": 2, "z": [ { "β": 1e2, "a": -0 }, 7.0 ], "a": null } }"#;
    let expected = r#"{"exportedAt":"x","files":{},"future":{"a":null,"z":[{"a":-0,"β":1e2},7.0],"é":2},"noteCount":0,"version":2}"#;
    assert_eq!(VaultExportManifest::decode(input.as_bytes()).unwrap().encoded(), expected.as_bytes());
}

fn assert_extreme_unknown_number(number: &str) {
    let input = format!(r#"{{"version":2,"exportedAt":"old","noteCount":1,"files":{{"keep.md":{{"sha256":"old","n":{number}}}}},"n":{number}}}"#);
    let expected = format!(r#"{{"exportedAt":"old","files":{{"keep.md":{{"n":{number},"sha256":"old"}}}},"n":{number},"noteCount":1,"version":2}}"#);
    let merged = format!(r#"{{"exportedAt":"1970-01-01T00:00:00Z","files":{{"keep.md":{{"n":{number},"sha256":"old"}},"other.md":{{"sha256":"new"}}}},"n":{number},"noteCount":2,"version":2}}"#);
    let result = VaultExportManifest::decode(input.as_bytes());
    assert_eq!(result.as_ref().ok().map(|manifest| manifest.encoded()), Some(expected.into_bytes()), "{number}: {result:?}");
    let stamps = BTreeMap::from([("other.md".to_owned(), crate::VaultExportManifestEntry::new("new".to_owned(), None))]);
    assert_eq!(result.ok().map(|manifest| manifest.merging(&stamps, 0).encoded()), Some(merged.into_bytes()), "{number}");
}

macro_rules! extreme_number_test {
    ($name:ident, $number:expr) => {
        #[test]
        fn $name() { assert_extreme_unknown_number(&$number.to_string()); }
    };
}

extreme_number_test!(extreme_unknown_positive_exponent, "1e400");
extreme_number_test!(extreme_unknown_negative_exponent, "-1e400");
extreme_number_test!(extreme_unknown_underflow_exponent, "1e-400");
extreme_number_test!(extreme_unknown_400_digit_integer, "9".repeat(400));
extreme_number_test!(extreme_unknown_long_fraction, "0.1234567890123456789012345678901234567890123456789012345678901234567890");

#[test]
fn extreme_version_huge_exponent_is_not_integer() {
    adapter_error(r#"{"version":1e400,"exportedAt":"old","noteCount":0,"files":{}}"#, "The export manifest's version is not an integer");
}

#[test]
fn extreme_version_400_digits_is_not_integer() {
    adapter_error(&format!(r#"{{"version":{},"exportedAt":"old","noteCount":0,"files":{{}}}}"#, "9".repeat(400)), "The export manifest's version is not an integer");
}

#[test]
fn extreme_note_count_huge_exponent_is_not_integer() {
    adapter_error(r#"{"version":2,"exportedAt":"old","noteCount":1e400,"files":{}}"#, "The export manifest's noteCount is not an integer");
}

#[test]
fn extreme_note_count_400_digits_is_not_integer() {
    adapter_error(&format!(r#"{{"version":2,"exportedAt":"old","noteCount":{},"files":{{}}}}"#, "9".repeat(400)), "The export manifest's noteCount is not an integer");
}

#[test]
fn bare_big_number_root_is_not_an_object() {
    for number in ["1e400".to_owned(), "9".repeat(400)] {
        adapter_error(&number, "The export manifest is not a JSON object");
    }
}

#[test]
fn invalid_utf8_in_key_is_invalid_json() {
    let result = VaultExportManifest::decode(b"{\"\xff\":0}");
    match result {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest is not valid JSON"),
        other => panic!("expected adapter error, got {other:?}"),
    }
}

#[test]
fn invalid_utf8_in_string_value_is_invalid_json() {
    let result = VaultExportManifest::decode(b"{\"version\":2,\"exportedAt\":\"old\",\"noteCount\":0,\"files\":{},\"x\":\"\xff\"}");
    match result {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest is not valid JSON"),
        other => panic!("expected adapter error, got {other:?}"),
    }
}
