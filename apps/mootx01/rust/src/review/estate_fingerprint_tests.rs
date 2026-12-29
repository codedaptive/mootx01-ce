// codechi:test zit
use super::estate_fingerprint;
use crate::review::DrawerInput;

/// Empty-estate fingerprint equals SHA-256 of the empty string.
///
/// SHA-256("") = e3b0c44298fc1c149afbf4c8996fb924... (first 32 chars).
#[test]
fn b2_u1_empty_estate_fingerprint() {
    let fp = estate_fingerprint(&[]);
    assert_eq!(fp, "sha256:e3b0c44298fc1c149afbf4c8996fb924:0");
}

/// Single-drawer estate fingerprint matches the known vector value.
#[test]
fn b2_u2_single_drawer_fingerprint() {
    let d = DrawerInput {
        id: "d1000000-0000-0000-0000-000000000001".to_string(),
        subject: None,
        content: String::new(),
        filed_at: String::new(),
        tombstoned_at: None,
        added_by: None,
    };
    let refs: Vec<&DrawerInput> = vec![&d];
    let fp = estate_fingerprint(&refs);
    // Expected from vector file (morning-single-drawer.json sourceEstateState).
    assert_eq!(fp, "sha256:88b343f61a9a4ebe4c31e08360ce8521:1");
}
