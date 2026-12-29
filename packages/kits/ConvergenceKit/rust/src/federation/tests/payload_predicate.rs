// codechi:test rit
//! `payload_row_predicate`: the IN predicate over a row key's spellings.

use super::*;
use super::support::*;

#[test]
fn payload_predicate_unchanged_for_uuid_spellings() {
    let key = Uuid::parse_str("abcdefab-cdef-abcd-efab-cdefabcdefab").unwrap();
    for value in [TypedValue::Uuid(key), TypedValue::Text(key.to_string()),
        TypedValue::Text(key.to_string().to_uppercase()),
        TypedValue::Text("AbCdEfAb-cDeF-aBcD-eFaB-cDeFaBcDeFaB".into())] {
        assert_payload_predicate(key, value, None);
    }
}

#[test]
fn payload_predicate_appends_non_uuid_text() {
    let key = Uuid::new_v4();
    assert_payload_predicate(key, TypedValue::Text("alpha".into()), Some(TypedValue::Text("alpha".into())));
}
