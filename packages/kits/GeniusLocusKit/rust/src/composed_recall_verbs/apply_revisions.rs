// EstateCoordinator::apply_revisions: marks explicit revisions on units from the supersedes reads.

use locus_kit::adjectives::State;
use locus_kit::filter::HydrationLevel;
use locus_kit::tunnel::TunnelReadDirection;
use locus_kit::tunnel_operational::TunnelKind;

use crate::composed_recall_operators::{self as ops, ComposedRevisionRow, ComposedUnit};
use crate::coordinator::{remap, EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::ids::member_ids;

impl EstateCoordinator {
    /// Mark explicit revisions on `units` (see
    /// `composed_recall_operators::apply_revisions` for the two rules). Reads:
    /// one batched active `supersedes` read with the members as targets, and
    /// one body-free by-id load (`get_drawers_at`, `Structured`) of the
    /// members for their lineage and lifecycle state. A tombstoned member
    /// takes no part.
    pub fn apply_revisions(
        &self,
        handle: &EstateHandle,
        units: &[ComposedUnit],
    ) -> Result<Vec<ComposedUnit>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let ids = member_ids(units);
        if ids.is_empty() {
            return Ok(ops::apply_revisions(units, &[], &[]));
        }
        let tunnels =
            self.active_tunnels_touching(handle, &[TunnelKind::Supersedes], &ids, TunnelReadDirection::Incoming)?;
        let rows: Vec<ComposedRevisionRow> = estate
            .get_drawers_at(&ids, HydrationLevel::Structured)
            .map_err(|e| VerbDispatchError::Verb(remap("applyRevisions", "", e)))?
            .into_iter()
            .filter(|d| d.tombstoned_at.is_none())
            .map(|d| ComposedRevisionRow {
                id: d.id.clone(),
                lineage: d.lineage_id.to_string().to_lowercase(),
                state_raw: State::from_raw(d.adjective_bitmap & 0x3F).raw_value(),
            })
            .collect();
        Ok(ops::apply_revisions(units, &tunnels, &rows))
    }
}
