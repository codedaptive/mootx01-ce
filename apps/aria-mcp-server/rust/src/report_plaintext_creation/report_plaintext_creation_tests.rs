// codechi:test rit
use super::report_plaintext_creation;
use genius_locus_kit::estate_open_posture::{EstateOpenPosture, EstateOpenPostureKind};
use std::path::Path;

#[test]
fn new_plaintext_declared_emits_the_exact_swift_notice() {
    let posture = EstateOpenPosture {
        kind: EstateOpenPostureKind::NewPlaintextDeclared,
        encryption_pending: false,
    };
    for (path, expected) in [
        (
            "/estates/example/estate.json",
            "ARIA_MCP: creating estate UNENCRYPTED — its manifest /estates/example/estate.json declares plaintext. Run `mootx01 upgrade` to encrypt.",
        ),
        (
            "/estates/notes été/estate.json",
            "ARIA_MCP: creating estate UNENCRYPTED — its manifest /estates/notes été/estate.json declares plaintext. Run `mootx01 upgrade` to encrypt.",
        ),
    ] {
        let mut lines = Vec::new();
        report_plaintext_creation(&posture, Path::new(path), |line| lines.push(line.to_string()));
        assert_eq!(lines, vec![expected], "manifest: {path}");
    }
}

#[test]
fn other_postures_emit_no_plaintext_creation_notice() {
    for (kind, encryption_pending) in [
        (EstateOpenPostureKind::ExistingEncrypted, false),
        (EstateOpenPostureKind::ExistingPlaintext, false),
        (EstateOpenPostureKind::ExistingPlaintext, true),
        (EstateOpenPostureKind::NewEncrypted, false),
    ] {
        let posture = EstateOpenPosture { kind, encryption_pending };
        let mut lines = Vec::new();
        report_plaintext_creation(&posture, Path::new("/estates/example/estate.json"), |line| {
            lines.push(line.to_string());
        });
        assert!(lines.is_empty(), "{posture:?}: {lines:?}");
    }
}
