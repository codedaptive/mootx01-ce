// codechi:test rit
use super::*;
use std::collections::HashSet;

#[test]
fn unrecognized_file_is_one_invalid_and_format_false() {
    for text in ["[]", "{}", r#"{"format_version":2}"#, "bad"] {
        let result = classify_import_bytes(text.as_bytes(), &HashSet::new(), 0);
        assert_eq!((result.candidate_count, result.recognized_count, result.duplicate_count, result.invalid_count, result.conflict_count, result.policy_exclusion_count, result.format_valid), (0, 0, 0, 1, 0, 0, false));
    }
}
#[test]
fn absent_or_non_array_records_are_empty() {
    for text in [r#"{"format_version":1}"#, r#"{"format_version":1,"records":{}}"#] {
        let result = classify_import_bytes(text.as_bytes(), &HashSet::new(), 0);
        assert_eq!((result.candidate_count, result.recognized_count, result.invalid_count, result.format_valid), (0, 0, 0, true));
    }
}
#[test]
fn occupied_lineage_is_duplicate_before_schema_validation() {
    let bytes = br#"{"format_version":1,"records":[{"id":"occupied"},{"id":"occupied"}]}"#;
    let occupied = HashSet::from([vault_kit::DrawerMapping::lineage_id("occupied")]);
    let result = classify_import_bytes(bytes, &occupied, 0);
    assert_eq!((result.candidate_count, result.recognized_count, result.duplicate_count, result.invalid_count, result.conflict_count), (2, 0, 1, 0, 1));
}
#[test]
fn schema_invalid_ids_and_repeat_ids_are_classified_in_order() {
    let bytes = br#"{"format_version":1,"records":[42,{}, {"id":""},{"id":"bad"},{"id":"bad"},{"id":"good","content":"Valid content","event_time":"2026-01-01T00:00:00Z","room":"inbox","kind":"prose","sensitivity":"normal","exportability":"private"}]}"#;
    let result = classify_import_bytes(bytes, &HashSet::new(), 0);
    assert_eq!((result.candidate_count, result.recognized_count, result.duplicate_count, result.invalid_count, result.conflict_count, result.policy_exclusion_count, result.format_valid), (6, 1, 0, 4, 1, 0, true));
}
