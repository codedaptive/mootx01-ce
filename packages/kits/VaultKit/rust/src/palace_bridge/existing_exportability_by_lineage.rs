use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity};
use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
use uuid::Uuid;

use super::PalaceBridge;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;

impl PalaceBridge {
    pub(super) fn existing_exportability_by_lineage(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<HashMap<Uuid, AdjectiveExportability>, VaultKitError> {
        let frame = RecallFrame {
            filter_chain: vec![
                Filter::CurrentlyBelieve,
                Filter::Any(vec![
                    Filter::UserConfirmed,
                    Filter::Unconfirmed,
                    Filter::AutomatedConfirmedOnly,
                ]),
                Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
                // Explicit ceiling so restricted/secret drawers are visible;
                // without it the evaluator's implicit floor hides them.
                Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
            ],
            hydration_level: HydrationLevel::Structured,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let drawers = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;
        let mut map: HashMap<Uuid, AdjectiveExportability> = HashMap::new();
        for d in drawers {
            // First-wins (newest-first ordering) gives the most recent
            // exportability per lineage — the value a reimport would supersede.
            map.entry(d.lineage_id).or_insert_with(|| d.exportability());
        }
        Ok(map)
    }
}
