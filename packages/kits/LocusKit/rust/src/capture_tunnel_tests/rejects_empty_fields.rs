// codechi:test zut
use super::support::{assert_invalid, sample_frame};

#[test]
fn rejects_empty_source_wing() {
    let mut f = sample_frame();
    f.source_wing = String::new();
    assert_invalid(f);
}
#[test]
fn rejects_empty_source_room() {
    let mut f = sample_frame();
    f.source_room = String::new();
    assert_invalid(f);
}
#[test]
fn rejects_empty_target_wing() {
    let mut f = sample_frame();
    f.target_wing = String::new();
    assert_invalid(f);
}
#[test]
fn rejects_empty_target_room() {
    let mut f = sample_frame();
    f.target_room = String::new();
    assert_invalid(f);
}
#[test]
fn rejects_empty_label() {
    let mut f = sample_frame();
    f.label = String::new();
    assert_invalid(f);
}
#[test]
fn rejects_empty_added_by() {
    let mut f = sample_frame();
    f.added_by = String::new();
    assert_invalid(f);
}
