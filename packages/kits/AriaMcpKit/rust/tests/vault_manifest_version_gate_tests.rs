// codechi:test rit
use aria_mcp::vault_manifest_version_gate::require_mergeable_manifest;
use vault_kit::{VaultExportManifest, VaultKitError};

#[test]
fn absent_manifest_returns() {
    assert!(require_mergeable_manifest(None).is_ok());
}

#[test]
fn legacy_manifest_returns() {
    let mut manifest = VaultExportManifest::empty();
    manifest.version = None;
    assert!(require_mergeable_manifest(Some(&manifest)).is_ok());
}

#[test]
fn current_version_returns() {
    let mut manifest = VaultExportManifest::empty();
    manifest.version = Some(2);
    assert!(require_mergeable_manifest(Some(&manifest)).is_ok());
}

#[test]
fn newer_version_is_refused() {
    let mut manifest = VaultExportManifest::empty();
    manifest.version = Some(3);
    match require_mergeable_manifest(Some(&manifest)) {
        Err(VaultKitError::AdapterError(message)) => assert_eq!(message, "The export manifest has version 3, newer than 2, so it is left unchanged"),
        other => panic!("expected adapter refusal, got {other:?}"),
    }
}
