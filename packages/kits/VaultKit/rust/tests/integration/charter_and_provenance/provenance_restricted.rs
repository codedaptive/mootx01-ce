//! Default-scope export carries no provenance location for a factoid's restricted source.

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

/// Default-scope export records no location for the factoid's RESTRICTED
/// provenance source. This test covers default scope only.
#[test]
fn provenance_tunnel_to_restricted_drawer_absent_from_default_export() {
    use locus_kit::adjectives::AdjectiveSensitivity;

    let (coord, handle) = open_simple("prov-restricted");

    // Capture a RESTRICTED source drawer.
    let mut restricted_frame = CaptureFrame::new(
        "Private journal entry.",
        CaptureChannel::Typed,
        "journal",
        LatticeAnchor::udc("000"),
        "owner",
        "test-v1",
    );
    restricted_frame.sensitivity = AdjectiveSensitivity::Restricted;
    let restricted_drawer = coord.capture(&handle, restricted_frame, NOW).expect("capture restricted");

    // Capture a normal factoid distilled from the restricted source.
    let factoid_frame = CaptureFrame::new(
        "Synthesized insight from private journal.",
        CaptureChannel::Typed,
        "factoids",
        LatticeAnchor::udc("001"),
        "distillation-daemon",
        "test-v1",
    );
    let factoid_drawer = coord.capture(&handle, factoid_frame, NOW).expect("capture factoid");

    let both = vec![restricted_drawer.clone(), factoid_drawer.clone()];
    let names = resolve_drawer_node_names(&coord, &handle, &both);
    let (restricted_wing, _) = names.get(&restricted_drawer.parent_node_id).cloned().unwrap_or_default();
    let (factoid_wing, _) = names.get(&factoid_drawer.parent_node_id).cloned().unwrap_or_default();

    capture_provenance_tunnel(
        &coord,
        &handle,
        ProvenanceEnd { drawer_id: &factoid_drawer.id, wing: &factoid_wing, room: "factoids" },
        ProvenanceEnd { drawer_id: &restricted_drawer.id, wing: &restricted_wing, room: "journal" },
    );

    let restricted_location = format!("{}/journal", restricted_wing);
    let mapping = DrawerMapping::new("test", "test-v1");
    let adapter = ObsidianAdapter::new();

    // Default scope must not carry the restricted source's provenance location.
    let vault_default = temp_vault("prov-restricted-default");
    let proj_default = mapping
        .export(&coord, &handle, NOW, VaultExportScope::Believed)
        .expect("export default");
    adapter.from_ir(&proj_default.notes, vault_default.path()).expect("from_ir default");
    let md_default = prov_all_markdown(vault_default.path());

    assert!(
        !md_default.contains(&restricted_location),
        "CAND-EXP-PROV: restricted source location '{}' must not appear in default-scope export; got:\n{}",
        restricted_location,
        md_default
    );
}
