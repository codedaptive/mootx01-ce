// codechi:test rit
//! Scenario 5: privacy marks inherit (ruling V3 A) on the new-cluster path
//! and on a fold-in.

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::frames::CaptureFrame;

use super::support::{fingerprint_all, open_one, sweep, CLUSTER_BODIES, DAY, NOW};

// ── 5. Privacy marks inherit (ruling V3 A) ────────────────────────────────

/// Capture a drawer with the given adjective sensitivity, feature flags and
/// exportability.
fn capture_flagged(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    body: &str,
    sensitivity: AdjectiveSensitivity,
    flags: i64,
    exportability: locus_kit::adjectives::AdjectiveExportability,
    at: i64,
) -> String {
    let mut frame = CaptureFrame::new(body, CaptureChannel::Typed, "inbox", LatticeAnchor::udc("000"), "sens-test", "test-model-v1");
    frame.sensitivity = sensitivity;
    frame.feature_flags = flags;
    frame.exportability = exportability;
    coord.capture(handle, frame, at).expect("capture").id
}

/// Swift twin: `vaultClassCluster_vagueCarriesBit30`.
#[test]
fn a_cluster_with_a_vault_class_drawer_makes_a_vault_class_vague_drawer_with_the_stricter_access() {
    use locus_kit::adjectives::AdjectiveExportability as X;
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;
    for body in CLUSTER_BODIES.iter().take(3) {
        capture_flagged(&coord, &handle, body, AdjectiveSensitivity::Normal, 0, X::Public, NOW);
    }
    capture_flagged(&coord, &handle, CLUSTER_BODIES[3], AdjectiveSensitivity::Elevated,
        DrawerFeatureFlags::IS_VAULT_CLASS, X::Public, NOW + 1000);
    assert_eq!(sweep(&coord, &handle, aged, &ConsolidationConfig::default()), 1);
    let all = coord.all_drawers(&handle).expect("all drawers");
    let vague = all.iter().find(|d| d.is_vague()).expect("vague drawer must exist");
    assert!(vague.is_vault_class(), "a vague drawer built from a vault-class drawer is vault-class");
    assert_eq!(vague.adjective_sensitivity(), AdjectiveSensitivity::Elevated, "the stricter sensitivity");
    assert_eq!(vague.exportability(), X::Private, "born private: stricter than every public input");
}

/// An unmarked drawer that matches the vault-import rule (channel ImportedFile,
/// actor not the JSON or palace importer) is vault-sourced, so the vague drawer
/// built from it carries bit 30. Swift twin:
/// `unmarkedVaultImportCluster_vagueCarriesBit30`.
#[test]
fn a_cluster_with_an_unmarked_vault_import_drawer_makes_a_vault_class_vague_drawer() {
    use locus_kit::adjectives::AdjectiveExportability as X;
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;
    for body in CLUSTER_BODIES.iter().take(3) {
        capture_flagged(&coord, &handle, body, AdjectiveSensitivity::Normal, 0, X::Public, NOW);
    }
    let mut frame = CaptureFrame::new(CLUSTER_BODIES[3], CaptureChannel::ImportedFile, "inbox", LatticeAnchor::udc("000"),
        "vault-author", "test-model-v1");
    frame.exportability = X::Public;
    coord.capture(&handle, frame, NOW + 1000).expect("capture");
    assert_eq!(sweep(&coord, &handle, aged, &ConsolidationConfig::default()), 1);
    let all = coord.all_drawers(&handle).expect("all drawers");
    assert!(all.iter().any(|d| !d.is_vague() && d.matches_vault_import_rule() && !d.is_vault_class()), "the source is unmarked");
    let vague = all.iter().find(|d| d.is_vague()).expect("vague drawer must exist");
    assert!(vague.is_vault_class(), "a vague drawer built from an unmarked vault-import drawer is vault-class");
}

/// Swift twin: `foldInOfVaultClass_v2CarriesBit30`.
#[test]
fn a_fold_in_of_a_vault_class_drawer_makes_the_v2_vague_drawer_vault_class() {
    use locus_kit::adjectives::AdjectiveExportability as X;
    let (coord, handle) = open_one();
    let aged = NOW + 91 * DAY;
    for (i, body) in CLUSTER_BODIES.iter().enumerate() {
        capture_flagged(&coord, &handle, body, AdjectiveSensitivity::Normal, 0, X::Private, NOW + i as i64 * 1000);
    }
    sweep(&coord, &handle, aged, &ConsolidationConfig::default());
    let first = coord.all_drawers(&handle).unwrap().into_iter().find(|d| d.is_vague()).expect("vague");
    assert!(!first.is_vault_class(), "no input was vault-class");

    let fifth = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist.";
    capture_flagged(&coord, &handle, fifth, AdjectiveSensitivity::Normal, DrawerFeatureFlags::IS_VAULT_CLASS, X::Private, aged + 1000);
    fingerprint_all(&coord, &handle, aged + 3_600_000);
    let mut fold_config = ConsolidationConfig::default();
    fold_config.hamming_ceiling = Some(90);
    let report = coord.consolidation_sweep_report(&handle, aged + 92 * DAY, &fold_config, None).expect("fold sweep");
    assert_eq!(report.fold_ins, 1);
    let all = coord.all_drawers(&handle).expect("all drawers");
    let v2 = all.iter()
        .find(|d| d.is_vague() && d.state() != locus_kit::adjectives::State::Superseded)
        .expect("one active vague version");
    assert!(v2.is_vault_class(), "the fold-in carries the folded vault drawer's mark");
}
