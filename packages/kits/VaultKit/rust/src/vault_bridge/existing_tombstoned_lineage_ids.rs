//! `VaultBridge::existing_tombstoned_lineage_ids`: the lineages an import must not resurrect.

use super::VaultBridge;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    adjectives::State,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use std::collections::HashSet;
use uuid::Uuid;

impl VaultBridge {
    pub(super) fn existing_tombstoned_lineage_ids(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
        active_lineage_ids: &HashSet<Uuid>,
    ) -> Result<HashSet<Uuid>, VaultKitError> {
        // Cluster B — withdrawn only (state = 18): explicit operator retraction.
        //
        // NOT Filter::UsedToBelieve (all of cluster B): Superseded (16) is a normal
        // content-update predecessor, Decayed (17) is matrix-confidence decay,
        // Expired (19) is TTL expiry — all three can coexist with an active
        // successor and must not block re-import. Only Withdrawn (18) means
        // "deliberately removed; do not resurface."
        let frame = RecallFrame {
            filter_chain: vec![Filter::State(State::Withdrawn)],
            hydration_level: HydrationLevel::Structured,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let withdrawn_drawers = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;
        let withdrawn_ids: HashSet<Uuid> = withdrawn_drawers
            .into_iter()
            .map(|d| d.lineage_id)
            .filter(|id| !active_lineage_ids.contains(id))
            .collect();

        let erased_ids = coordinator
            .tombstoned_lineage_ids(handle)
            .map_err(verb_dispatch_failure)?;

        Ok(withdrawn_ids.union(&erased_ids).copied().collect())
    }
}
