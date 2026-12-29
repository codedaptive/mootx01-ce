// codechi:test rit
use super::report_encryption_pending;
use genius_locus_kit::estate_open_posture::{
    EstateOpenPosture, EstateOpenPostureKind, ENCRYPTION_PENDING_NOTICE,
};

/// Collect every line `report_encryption_pending` hands its sink.
fn lines_for(posture: EstateOpenPosture) -> Vec<String> {
    let mut lines = Vec::new();
    report_encryption_pending(&posture, |line| lines.push(line.to_string()));
    lines
}

/// Pending: exactly one line, the library's notice under the warning
/// prefix the Swift port also prints. Dropping the `warn` call, or
/// hard-coding other text, makes this red.
#[test]
fn pending_estate_emits_the_library_notice() {
    let lines = lines_for(EstateOpenPosture {
        kind: EstateOpenPostureKind::ExistingPlaintext,
        encryption_pending: true,
    });
    assert_eq!(lines, vec![format!("ARIA_MCP warning: {ENCRYPTION_PENDING_NOTICE}")]);
    assert_eq!(lines, vec!["ARIA_MCP warning: encryption pending: run mootx01 upgrade".to_string()]);
}

/// Not pending: nothing at all, for a plaintext and an encrypted open.
/// Emitting unconditionally makes this red.
#[test]
fn estate_not_pending_emits_nothing() {
    for kind in [EstateOpenPostureKind::ExistingPlaintext, EstateOpenPostureKind::ExistingEncrypted] {
        let lines = lines_for(EstateOpenPosture { kind, encryption_pending: false });
        assert!(lines.is_empty(), "{kind:?}: {lines:?}");
    }
}
