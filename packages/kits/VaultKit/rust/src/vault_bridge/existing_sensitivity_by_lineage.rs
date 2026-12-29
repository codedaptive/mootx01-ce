//! `VaultBridge::existing_sensitivity_by_lineage`: the current tier of every believed drawer.

use super::VaultBridge;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use uuid::Uuid;

impl VaultBridge {
    pub(super) fn existing_sensitivity_by_lineage(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<std::collections::HashMap<Uuid, AdjectiveSensitivity>, VaultKitError> {
        let frame = RecallFrame {
            filter_chain: vec![
                Filter::CurrentlyBelieve,
                Filter::Any(vec![
                    Filter::UserConfirmed,
                    Filter::Unconfirmed,
                    Filter::AutomatedConfirmedOnly,
                ]),
                Filter::Any(vec![Filter::Trustworthy, Filter::RequiresConfirmation]),
                Filter::SensitivityAtMost(AdjectiveSensitivity::Secret),
            ],
            hydration_level: HydrationLevel::Structured,
            // limit 10_000_000 = "all drawers" (full-scan intent). Without an
            // explicit limit the recall scan caps at the candidate floor (256),
            // silently missing drawers #257+ on estates with >256 drawers and
            // weakening the no-downgrade sensitivity floor.
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let drawers = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;
        let mut map: std::collections::HashMap<Uuid, AdjectiveSensitivity> =
            std::collections::HashMap::new();
        for drawer in drawers {
            let tier = drawer.adjective_sensitivity();
            map.entry(drawer.lineage_id)
                .and_modify(|cur| {
                    if tier.raw_value() > cur.raw_value() {
                        *cur = tier;
                    }
                })
                .or_insert(tier);
        }
        Ok(map)
    }
}
