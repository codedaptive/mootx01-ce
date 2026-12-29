// codechi:test zut
//! Vector 7: the suite reaches the seam only through `persistence_kit::test_support`.

/// Vector 7: this suite's files (the root and each file under it) reach the seam only
/// through `persistence_kit::test_support` and name no EstateEncryption path. The
/// forbidden identifier is assembled from two literals, so this assertion's own source
/// does not contain it.
#[test]
fn seam_is_reached_only_through_persistence_kit_test_support() {
    let forbidden = concat!("estate", "_encryption");
    let source = concat!(
        include_str!("../sqlite_init_seam_forward_tests.rs"),
        include_str!("support.rs"),
        include_str!("routed_open.rs"),
        include_str!("scope.rs"),
        include_str!("source_import.rs"),
    );
    assert!(
        !source.contains(forbidden),
        "this file must reach the seam through persistence_kit::test_support, not an EstateEncryption path"
    );
}
