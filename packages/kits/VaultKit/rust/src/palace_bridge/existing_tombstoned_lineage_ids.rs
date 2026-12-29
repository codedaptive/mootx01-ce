use std::collections::HashSet;

use genius_locus_kit::handle::EstateHandle;
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use uuid::Uuid;

use super::PalaceBridge;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;

impl PalaceBridge {
    pub(super) fn existing_tombstoned_lineage_ids(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<HashSet<Uuid>, VaultKitError> {
        let frame = RecallFrame {
            filter_chain: vec![Filter::UsedToBelieve],
            hydration_level: HydrationLevel::Structured,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let withdrawn = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;
        let withdrawn_ids: HashSet<Uuid> = withdrawn.into_iter().map(|d| d.lineage_id).collect();
        let erased_ids = coordinator
            .tombstoned_lineage_ids(handle)
            .map_err(verb_dispatch_failure)?;
        Ok(withdrawn_ids.union(&erased_ids).copied().collect())
    }
}
