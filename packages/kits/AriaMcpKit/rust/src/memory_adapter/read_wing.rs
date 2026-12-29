//! `read_wing`: the adapter wing's visible drawers, behind the adapter's sensitivity gate.

use super::adapter_paths::ADAPTER_WING;
use super::storage_failure::storage_failure;
use crate::estate_registry::OpenEstate;
use locus_kit::drawer::Drawer;

/// Sensitivity gate for the `memory` surface: only Normal-tier drawers
/// (adjective sensitivity Normal / Elevated) are visible. `memory` is a
/// bulk, path-addressed read/write surface with no grant ceremony, so it
/// matches BitmapEvaluator's default no-claims recall posture
/// (`sensitivityAtMost(.elevated)`, data-movement privacy tiers): Restricted and
/// Secret drawers neither list nor resolve here. The adjective axis is the
/// access-gate-relevant tier (spec § 12.4, the adapter's read posture) — the
/// provenance sensitivity axis is deliberately NOT consulted.
fn drawer_visible_to_adapter(drawer: &Drawer) -> bool {
    drawer.tombstoned_at.is_none()
        && (drawer.adjective_bitmap & 0x3F) < 4
        && drawer.adjective_sensitivity().is_bulk_exportable()
}

/// The visible drawers of the adapter wing with their room names, read once
/// per call. A failed read is the wing storage-failure reply.
pub(super) fn read_wing(estate: &OpenEstate) -> Result<Vec<(Drawer, String)>, serde_json::Value> {
    let coord = estate.coord.lock().unwrap();
    let all = coord.all_drawers(&estate.handle)
        .map_err(|e| storage_failure("reading the memories wing", &e))?;
    let names = coord.try_resolve_drawer_node_names(&estate.handle,
        &all.iter().map(|d| d.parent_node_id.clone()).collect::<Vec<_>>())
        .map_err(|e| storage_failure("reading the memories wing", &e))?;
    Ok(all.into_iter().filter_map(|d| {
        if !drawer_visible_to_adapter(&d) { return None; }
        let (w, r) = names.get(&d.parent_node_id)?;
        if w != ADAPTER_WING { return None; }
        Some((d, r.clone()))
    }).collect())
}
