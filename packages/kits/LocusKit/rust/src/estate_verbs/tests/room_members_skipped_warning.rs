// codechi:test zut
use crate::estate_verbs::room_members_skipped_warning::room_members_skipped_warning;

#[test]
fn room_members_skipped_warning_counts() {
    assert_eq!(room_members_skipped_warning(0), None);
    for (skipped, expected) in [(1, "1"), (3, "3")] {
        let warning = room_members_skipped_warning(skipped).unwrap();
        assert!(warning.split(|c: char| !c.is_ascii_digit()).any(|token| token == expected));
    }
}
