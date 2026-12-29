// codechi:test zut
use genius_locus_kit::GeniusLocusKitError;

use super::describe_admission_refusal;

#[test]
fn describe_admission_refusal_gives_each_refusal_its_text() {
    let estate_uuid = [
        0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x47, 0x08, 0x89, 0x0A, 0xBC, 0xDE, 0xF0, 0x12, 0x34, 0x56,
    ];
    let rows = [
        (
            "duplicate estate",
            GeniusLocusKitError::DuplicateEstate { estate_uuid },
            "estate a1b2c3d4-e5f6-4708-890a-bcdef0123456 is already served; an estate is served once",
        ),
        (
            "estate open failed",
            GeniusLocusKitError::EstateOpenFailed { detail: "owner is empty".to_string() },
            "estate open failed: owner is empty",
        ),
    ];
    let failed: Vec<_> = rows
        .iter()
        .map(|(name, error, expected)| (name, describe_admission_refusal(error), expected))
        .filter(|(_, actual, expected)| actual != *expected)
        .collect();
    assert!(failed.is_empty(), "failed rows (name, actual, expected): {failed:?}");
}
