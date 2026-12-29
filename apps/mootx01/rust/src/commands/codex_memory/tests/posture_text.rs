// codechi:test rit
use super::super::*;

#[test]
fn an_empty_estate_file_reports_that_it_opens_as_a_new_estate() {
    use persistence_kit::estate_migration::EstateFileState;
    assert_eq!(posture_text(EstateFileState::Empty), "empty (opens as a new estate)");
    assert_eq!(posture_text(EstateFileState::Absent), "absent");
}
