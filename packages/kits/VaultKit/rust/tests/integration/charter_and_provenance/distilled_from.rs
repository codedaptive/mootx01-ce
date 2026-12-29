//! `_distilled_from` provenance round trip: the export body carries no provenance link text
//! and the import reconstructs no `_distilled_from` tunnel.
//!
//! Past the 150-line limit: the test is one export-then-import scenario, kept whole
//! because splitting it would break the scenario across tests.

use std::sync::{Arc, Mutex};

use locus_kit::{
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::{CaptureFrame, TunnelCaptureFrame},
    tunnel_operational::{TunnelKind, TunnelOriginClass},
};
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultAdapter, VaultExportScope};
use vault_kit::drawer_mapping::resolve_drawer_node_names;

use crate::charter_support::{bridge, current_drawers, open_simple, temp_vault, NOW};

use super::support::walkdir_md;

// ─────────────────────────────────────────────────────────────────
// `_distilled_from` provenance as tunnel, not body text
// ─────────────────────────────────────────────────────────────────

/// A factoid with a `_distilled_from` provenance tunnel must round-trip
/// export → import such that:
///   1. The exported vault note body does NOT contain `_distilled_from` text.
///   2. After import, the factoid drawer content is clean (matches original).
///   3. No `_distilled_from` tunnel leaves the factoid's wing in the re-imported estate.
///
/// `_distilled_from` tunnels must stay out of `note.links`: rendering them there
/// would append them as markdown links to the note body, corrupting the factoid
/// content on re-import.
///
/// Export writes no `distilled_from_sources` key, and import reconstructs no
/// provenance tunnels.
#[test]
fn distilled_from_export_clean_body_and_no_tunnel_reconstruction_on_import() {
    // --- Source estate: plain open (no provision; hint seeding not needed). ---
    let (coord1, handle1) = open_simple("distilled-source");

    let factoid_content = "Distilled factoid: the essence of the source.".to_owned();

    // Capture the source memory drawer.
    let source_frame = CaptureFrame::new(
        "Original source memory content.",
        CaptureChannel::Typed,
        "raw-memories",
        LatticeAnchor::udc("000"),
        "hint-prov-test",
        "test-v1",
    );
    let source_drawer = coord1
        .capture(&handle1, source_frame, NOW)
        .expect("capture source drawer");

    // Capture the factoid drawer in "_distilled".
    let factoid_frame = CaptureFrame::new(
        factoid_content.as_str(),
        CaptureChannel::Typed,
        "_distilled",
        LatticeAnchor::udc("001"),
        "distillation-daemon",
        "test-v1",
    );
    let factoid_drawer = coord1
        .capture(&handle1, factoid_frame, NOW)
        .expect("capture factoid drawer");

    // Create the `_distilled_from` tunnel (factoid → source) by hand.
    // Resolve wing/room display names from the node tree.
    let both_drawers = vec![factoid_drawer.clone(), source_drawer.clone()];
    let node_names = resolve_drawer_node_names(&coord1, &handle1, &both_drawers);
    let (factoid_wing, _) = node_names.get(&factoid_drawer.parent_node_id).cloned().unwrap_or_default();
    let (source_wing, source_room) = node_names.get(&source_drawer.parent_node_id).cloned().unwrap_or_default();

    let estate1 = coord1.estate_for(&handle1).expect("estate_for source");
    let mut provenance_frame = TunnelCaptureFrame::new(
        factoid_wing.clone(),
        "_distilled".to_owned(),
        source_wing.clone(),
        source_room.clone(),
        "_distilled_from".to_owned(),
        "distillation-daemon".to_owned(),
    );
    provenance_frame.source_drawer_id = Some(factoid_drawer.id.clone());
    provenance_frame.target_drawer_id = Some(source_drawer.id.clone());
    provenance_frame.kind = TunnelKind::References;
    provenance_frame.origin_class = TunnelOriginClass::Derived;
    estate1
        .capture_tunnel(provenance_frame, NOW)
        .expect("capture provenance tunnel");

    // Export the estate to the vault.
    let vault = temp_vault("bug-n");
    let mapping = DrawerMapping::new("hint-prov-test", "test-v1");
    let projection = mapping
        .export(&coord1, &handle1, NOW, VaultExportScope::Believed)
        .expect("mapping.export");
    let adapter = ObsidianAdapter::new();
    adapter
        .from_ir(&projection.notes, vault.path())
        .expect("adapter.from_ir");

    // --- Assertion 1: factoid vault file must NOT contain `_distilled_from` text. ---
    // Select the factoid note under _distilled/. The export writes an index.md beside it, dropped by
    // name; log.md is dropped too, though the export never writes one. The walk order is unspecified,
    // so exactly one candidate is asserted rather than taking the first.
    let all_vault_files = walkdir_md(vault.path());
    let candidates: Vec<_> = all_vault_files
        .iter()
        .filter(|p| p.components().any(|c| c.as_os_str() == "_distilled"))
        .filter(|p| !matches!(p.file_name().and_then(|n| n.to_str()), Some("index.md" | "log.md")))
        .collect();
    assert_eq!(
        candidates.len(),
        1,
        "exactly one factoid vault file must exist under _distilled/ besides index.md and log.md; candidates: {:?}",
        candidates
    );
    let factoid_text =
        std::fs::read_to_string(candidates[0]).expect("read factoid vault file");

    assert!(
        !factoid_text.contains("_distilled_from"),
        "Bug N: factoid vault body must NOT contain '_distilled_from' link text; got:\n{}",
        factoid_text
    );
    // The export must not write a provenance sources key.
    assert!(
        !factoid_text.contains("distilled_from_sources"),
        "factoid vault export must not write the 'distilled_from_sources' key; got:\n{}",
        factoid_text
    );

    let (coord2, handle2) = open_simple("distilled-target");
    let coord2 = Arc::new(Mutex::new(coord2));
    let import_report = bridge(&coord2)
        .import_vault(vault.path(), &handle2, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
        .expect("import_vault");
    assert!(
        import_report.drawers_written >= 1,
        "Bug N: at least the factoid drawer must be imported; drawers_written={}",
        import_report.drawers_written
    );

    let coord2 = coord2.lock().unwrap();
    let imported = current_drawers(&coord2, &handle2);
    let imported_names = resolve_drawer_node_names(&coord2, &handle2, &imported);
    let imported_factoid = imported.iter().find(|d| {
        imported_names.get(&d.parent_node_id).map(|(_, r)| r.as_str()) == Some("_distilled")
    });
    let factoid = imported_factoid.expect("factoid drawer must be imported");

    assert_eq!(
        factoid.content, factoid_content,
        "Bug N: factoid content must be clean after round-trip — no '_distilled_from' link appended"
    );
    assert!(
        !factoid.content.contains("_distilled_from"),
        "Bug N: factoid content must not contain the provenance link text; got: {:?}",
        factoid.content
    );

    // --- Assertion 3: NO `_distilled_from` tunnel is reconstructed. ---
    // Export dropped the `_distilled_from` link, so the import has none to rebuild
    // the tunnel from; a `distilled_from_sources` key in an old export is ignored.
    let (factoid_wing_imported, _) = imported_names.get(&factoid.parent_node_id).cloned().unwrap_or_default();
    let estate2 = coord2.estate_for(&handle2).expect("estate_for target");
    let tunnels = estate2
        .tunnels_from_wing(&factoid_wing_imported)
        .expect("tunnels_from_wing");
    assert!(
        tunnels.iter().all(|t| t.label != "_distilled_from"),
        "import must NOT reconstruct _distilled_from tunnels"
    );
}
