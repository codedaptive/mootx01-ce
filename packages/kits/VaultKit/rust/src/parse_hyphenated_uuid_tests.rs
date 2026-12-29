// codechi:test zut
use crate::parse_hyphenated_uuid::parse_hyphenated_uuid;
use uuid::Uuid;

#[test]
fn accepts_lowercase_hyphenated_uuid() {
    assert_eq!(parse_hyphenated_uuid("abcdef12-3456-789a-bcde-f123456789ab"),
        Some(Uuid::from_u128(0xabcdef123456789abcdef123456789ab)));
}

#[test]
fn accepts_uppercase_hyphenated_uuid() {
    assert_eq!(parse_hyphenated_uuid("ABCDEF12-3456-789A-BCDE-F123456789AB"),
        Some(Uuid::from_u128(0xabcdef123456789abcdef123456789ab)));
}

#[test]
fn accepts_mixed_case_hyphenated_uuid() {
    assert_eq!(parse_hyphenated_uuid("AbCdEf12-3456-789a-BcDe-F123456789aB"),
        Some(Uuid::from_u128(0xabcdef123456789abcdef123456789ab)));
}

#[test]
fn rejects_simple_uuid() {
    assert_eq!(parse_hyphenated_uuid("abcdef123456789abcdef123456789ab"), None);
}

#[test]
fn rejects_braced_uuid() {
    assert_eq!(parse_hyphenated_uuid("{abcdef12-3456-789a-bcde-f123456789ab}"), None);
}

#[test]
fn rejects_urn_uuid() {
    assert_eq!(parse_hyphenated_uuid("urn:uuid:abcdef12-3456-789a-bcde-f123456789ab"), None);
}

#[test]
fn rejects_empty_string() {
    assert_eq!(parse_hyphenated_uuid(""), None);
}

#[test]
fn rejects_leading_whitespace() {
    assert_eq!(parse_hyphenated_uuid(" abcdef12-3456-789a-bcde-f123456789ab"), None);
}

#[test]
fn rejects_trailing_whitespace() {
    assert_eq!(parse_hyphenated_uuid("abcdef12-3456-789a-bcde-f123456789ab "), None);
}

#[test]
fn rejects_misplaced_hyphen_in_36_char_string() {
    assert_eq!(parse_hyphenated_uuid("abcdef1-23456-789a-bcde-f123456789ab"), None);
}

#[test]
fn rejects_non_hex_character() {
    assert_eq!(parse_hyphenated_uuid("gbcdef12-3456-789a-bcde-f123456789ab"), None);
}
