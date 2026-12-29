//! `ServiceInner::startup_mapped_lineages`: the startup preview of the lineage
//! each note imports into.

use std::collections::{HashMap, HashSet};

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer::Drawer;
use uuid::Uuid;

use super::service_inner::ServiceInner;
use crate::drawer_mapping::{resolve_drawer_node_names, DrawerMapping};
use crate::note_ir::NoteIR;

impl ServiceInner {
    /// Preview the importer's frame resolution from the carried-lineage rows
    /// `drawers`, keyed by each note's stable source key.
    /// `DrawerMapping::build_note_frame` decides moot_id versus the path
    /// lineage with its foreign-path hijack guard; export paths use the node
    /// names and slug. This is not the importer's whole-estate snapshot
    /// (`VaultBridge::existing_drawer_state` uses a filtered recall, and the
    /// importer has a wider tombstone set), so the lineage previewed here can
    /// differ from the one the import writes. The previewed lineage is the one
    /// `ConflictDecision::at_restart` decides a note with no baseline against
    /// (its stamp, believed row and S-35 row matches), so a divergence can
    /// change that verdict: conflict, await export, skip, or import with or
    /// without a stampless record. A note with no frame is left out and takes
    /// the ordinary import path.
    ///
    /// Swift's node-name lookup can throw and fail the batch; the Rust
    /// `resolve_drawer_node_names` cannot fail, and an unresolved node gives
    /// its lineage no source key.
    pub(super) fn startup_mapped_lineages(&self, notes: &[NoteIR], drawers: &[Drawer]) -> HashMap<String, Uuid> {
        let believed: Vec<Drawer> = drawers
            .iter()
            .filter(|drawer| drawer.is_currently_believed() && drawer.tombstoned_at.is_none())
            .cloned()
            .collect();
        let node_names = resolve_drawer_node_names(&self.coordinator(), &self.handle, &believed);
        let mut contents: HashMap<Uuid, String> = HashMap::new();
        let mut sensitivities: HashMap<Uuid, AdjectiveSensitivity> = HashMap::new();
        let mut source_keys: HashMap<Uuid, String> = HashMap::new();
        for drawer in &believed {
            contents.entry(drawer.lineage_id).or_insert_with(|| drawer.content.clone());
            let sensitivity = drawer.adjective_sensitivity();
            if sensitivities.get(&drawer.lineage_id).map_or(true, |known| sensitivity.raw_value() > known.raw_value()) {
                sensitivities.insert(drawer.lineage_id, sensitivity);
            }
            if let Some((wing, room)) = node_names.get(&drawer.parent_node_id) {
                source_keys.entry(drawer.lineage_id).or_insert_with(|| {
                    format!("{wing}/{room}/{}", DrawerMapping::slug(&drawer.content, &drawer.lineage_id.to_string()))
                });
            }
        }
        let lineage_ids: HashSet<Uuid> = contents.keys().copied().collect();
        let tombstones: HashSet<Uuid> = drawers
            .iter()
            .filter(|drawer| drawer.tombstoned_at.is_some() || drawer.state() == State::Tombstoned)
            .map(|drawer| drawer.lineage_id)
            .collect();
        let mapping = DrawerMapping::default();
        let (mut skipped, mut unchanged, mut tombstoned) = (0, 0, 0);
        notes
            .iter()
            .filter_map(|note| {
                let (frame, _, _) = mapping.build_note_frame(
                    note,
                    &lineage_ids,
                    &sensitivities,
                    &tombstones,
                    &contents,
                    &source_keys,
                    &mut skipped,
                    &mut unchanged,
                    &mut tombstoned,
                )?;
                Some((note.stable_source_key.clone(), frame.lineage_id?))
            })
            .collect()
    }
}
