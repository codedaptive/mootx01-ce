// codechi:test rit
use super::*;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use uuid::Uuid;

const LOWER: &str = "0a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const UPPER: &str = "0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D";

#[test]
fn id_spellings_are_upper_then_lower() {
    let id = Uuid::parse_str(LOWER).unwrap();
    assert_eq!(id_spellings(&id), vec![UPPER.to_string(), LOWER.to_string()]);
    let digits = Uuid::parse_str("00000000-0000-4000-8000-000000000001").unwrap();
    assert_eq!(id_spellings(&digits), vec!["00000000-0000-4000-8000-000000000001".to_string()]);
}

#[test]
fn text_spellings_keep_the_given_text_first() {
    assert_eq!(text_id_spellings(LOWER), vec![LOWER.to_string(), UPPER.to_string()]);
    assert_eq!(text_id_spellings(UPPER), vec![UPPER.to_string(), LOWER.to_string()]);
    let mixed = "0a1B2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
    assert_eq!(text_id_spellings(mixed), vec![mixed.to_string(), UPPER.to_string(), LOWER.to_string()]);
    // Not a hyphenated UUID: as given only, including Rust-only parse forms.
    assert_eq!(text_id_spellings("Room-A"), vec!["Room-A".to_string()]);
    let simple = "0a1b2c3d4e5f4a6b8c7d9e0f1a2b3c4d";
    assert_eq!(text_id_spellings(simple), vec![simple.to_string()]);
    // A UUID followed by a NUL is non-UUID text: only its complete bytes match.
    for tail in ["\0", "\0junk"] {
        let text = format!("{LOWER}{tail}");
        assert_eq!(text_id_spellings(&text), vec![text.clone()]);
        assert_eq!(id_key(&text), text);
    }
}

#[test]
fn key_folds_the_two_spellings() {
    assert_eq!(id_key(LOWER), UPPER);
    assert_eq!(id_key(UPPER), UPPER);
    assert_eq!(id_key("Room-A"), "Room-A");
}

#[test]
fn predicates_are_text_in_lists() {
    let col = Column::new("nodes", "id");
    let id = Uuid::parse_str(LOWER).unwrap();
    let want = StoragePredicate::In(
        col.clone(),
        vec![TypedValue::Text(UPPER.to_string()), TypedValue::Text(LOWER.to_string())],
    );
    assert_eq!(format!("{:?}", id_eq(col.clone(), &id)), format!("{want:?}"));
    assert_eq!(format!("{:?}", text_id_eq(col.clone(), UPPER)), format!("{want:?}"));
    let both = text_id_in(col.clone(), &[LOWER, UPPER, "x"]);
    let want_both = StoragePredicate::In(
        col,
        vec![
            TypedValue::Text(LOWER.to_string()),
            TypedValue::Text(UPPER.to_string()),
            TypedValue::Text("x".to_string()),
        ],
    );
    assert_eq!(format!("{both:?}"), format!("{want_both:?}"));
}
