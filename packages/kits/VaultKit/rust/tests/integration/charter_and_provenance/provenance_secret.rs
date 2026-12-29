//! Export carries no provenance location for a factoid's secret source.

use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultAdapter, VaultExportScope};
use vault_kit::drawer_mapping::resolve_drawer_node_names;

use crate::charter_support::{open_simple, temp_vault, NOW};

use super::support::{capture_provenance_tunnel, prov_all_markdown, ProvenanceEnd};

// ─────────────────────────────────────────────────────────────────
// Provenance tunnel target privacy
// ─────────────────────────────────────────────────────────────────

/// Export carries no provenance location for a factoid's SECRET source.
/// Secret drawers are excluded from bulk export.
#[test]
fn provenance_tunnel_to_secret_drawer_absent_from_export() {
    use locus_kit::adjectives::AdjectiveSensitivity;

    let (coord, handle) = open_simple("prov-secret");

    // Capture a SECRET source drawer. Its wing/room must never appear in export output.
    let mut secret_frame = CaptureFrame::new(
        "Sensitive therapy session notes.",
        CaptureChannel::Typed,
        "Personal",                     // the location that must not leak
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    secret_frame.sensitivity = AdjectiveSensitivity::Secret;
    let secret_drawer = coord.capture(&handle, secret_frame, NOW).expect("capture secret");

    // Capture a normal factoid that was distilled FROM the secret source.
    let factoid_frame = CaptureFrame::new(
        "Distilled insight from private notes.",
        CaptureChannel::Typed,
        "factoids",
        LatticeAnchor::udc("001"),
        "distillation-daemon",
        "test-v1",
    );
    let factoid_drawer = coord.capture(&handle, factoid_frame, NOW).expect("capture factoid");

    // Resolve display names.
    let both = vec![secret_drawer.clone(), factoid_drawer.clone()];
    let names = resolve_drawer_node_names(&coord, &handle, &both);
    let (secret_wing, _) = names.get(&secret_drawer.parent_node_id).cloned().unwrap_or_default();
    let (factoid_wing, _) = names.get(&factoid_drawer.parent_node_id).cloned().unwrap_or_default();

    // Wire the _distilled_from provenance tunnel: factoid → secret source.
    capture_provenance_tunnel(
        &coord,
        &handle,
        ProvenanceEnd { drawer_id: &factoid_drawer.id, wing: &factoid_wing, room: "factoids" },
        ProvenanceEnd { drawer_id: &secret_drawer.id, wing: &secret_wing, room: "Personal" },
    );

    // Export under the default scope (Believed). Secret drawers are excluded.
    let vault = temp_vault("prov-secret");
    let mapping = DrawerMapping::new("test", "test-v1");
    let projection = mapping
        .export(&coord, &handle, NOW, VaultExportScope::Believed)
        .expect("export");
    let adapter = ObsidianAdapter::new();
    adapter.from_ir(&projection.notes, vault.path()).expect("from_ir");

    let all_md = prov_all_markdown(vault.path());

    // The secret source content must not appear in the vault.
    assert!(
        !all_md.contains("Sensitive therapy session notes."),
        "secret drawer content must never appear in export"
    );

    // The factoid must be exported (it is Normal tier).
    assert!(
        all_md.contains("Distilled insight from private notes."),
        "factoid must appear in export (Normal tier)"
    );

    // Export must not carry the secret source's provenance location.
    let secret_location = format!("{}/Personal", secret_wing);
    assert!(
        !all_md.contains(&secret_location),
        "CAND-EXP-PROV: secret source location '{}' must not appear in exported frontmatter; got:\n{}",
        secret_location,
        all_md
    );
}
