//! `lineage_screen_survivors`: the resident inbound screen on the estate's
//! existing lineages.

use super::inbound_lineage_ids::inbound_lineage_ids;
use crate::note_ir::NoteIR;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer::Drawer;
use std::collections::HashSet;
use uuid::Uuid;

/// The notes whose inbound lineages carry no restricted or secret drawer, in
/// their input order. `drawers` are the estate's rows on those lineages; any
/// such row protects its lineage, whatever its state, even when another row of
/// the lineage is normal.
///
/// A rejection is not logged: vault-kit has no logging dependency (the Swift
/// port logs a private notice per rejected note).
pub fn lineage_screen_survivors(notes: Vec<NoteIR>, drawers: &[Drawer]) -> Vec<NoteIR> {
    let protected: HashSet<Uuid> = drawers
        .iter()
        .filter(|drawer| {
            matches!(
                drawer.adjective_sensitivity(),
                AdjectiveSensitivity::Restricted | AdjectiveSensitivity::Secret
            )
        })
        .map(|drawer| drawer.lineage_id)
        .collect();
    notes
        .into_iter()
        .filter(|note| inbound_lineage_ids(note).is_disjoint(&protected))
        .collect()
}
