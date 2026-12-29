// codechi:test zut
use super::undecodable_verdict::undecodable_verdict;
use super::*;

#[test]
fn undecodable_verdict_flags_only_corruption() {
    let corrupt = LocusKitError::CorruptStoredValue {
        table: "drawers".into(),
        column: "lineageID".into(),
        stored_text: "not-a-uuid".into(),
    };
    let cases = [
        ("skipped by storage", 1, None, Ok(Some(true))),
        ("no row", 0, None, Ok(None)),
        ("decodes", 0, Some(Ok(sample_drawer("d1", "w", "r", "good"))), Ok(Some(false))),
        ("corrupt value", 0, Some(Err(corrupt)), Ok(Some(true))),
        (
            "other decode error",
            0,
            Some(Err(LocusKitError::InvalidContent("unreadable".into()))),
            Err(LocusKitError::InvalidContent("unreadable".into())),
        ),
    ];
    for (name, skipped, first, expected) in cases {
        assert_eq!(undecodable_verdict(skipped, first), expected, "{name}");
    }
}
