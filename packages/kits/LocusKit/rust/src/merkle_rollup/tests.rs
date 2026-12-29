// codechi:test rit
use super::deterministic_uuid;
use persistence_kit::row_key_derivation::deterministic_row_key;

/// `deterministic_uuid` is the lockstep sibling of `deterministic_row_key`
/// (see that file's header): the same parse rule and the same derivation.
/// UUID text passes through; the simple, braced and urn forms and a
/// NUL-tailed UUID are not UUID text and derive (LOCUSKIT_SPEC B-7c).
#[test]
fn deterministic_uuid_takes_only_hyphenated_uuid_text() {
    let hyphenated = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D";
    let id = uuid::Uuid::try_parse(hyphenated).unwrap();
    assert_eq!(deterministic_uuid(hyphenated), id);
    assert_eq!(deterministic_uuid(&hyphenated.to_lowercase()), id);
    for text in [
        "a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d",
        "{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}",
        "urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d",
        "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\0x",
        "drawer-slug",
    ] {
        assert_ne!(deterministic_uuid(text), id, "{text:?} is not UUID text");
        assert_eq!(deterministic_uuid(text), deterministic_row_key(text), "{text:?}: lockstep with the row key");
    }
}
