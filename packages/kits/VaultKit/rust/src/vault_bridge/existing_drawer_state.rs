//! `VaultBridge::existing_drawer_state`: the existing-drawer snapshot.

use super::drawer_state::DrawerState;
use super::VaultBridge;
use crate::drawer_mapping::DrawerMapping;
use crate::error::{verb_dispatch_failure, VaultKitError};
use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    filter::{Filter, HydrationLevel, Ordering, RecallFrame},
};
use std::collections::HashSet;
use uuid::Uuid;

impl VaultBridge {
    pub(super) fn existing_drawer_state(
        &self,
        coordinator: &EstateCoordinator,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<DrawerState, VaultKitError> {
        // limit 10_000_000 = "all drawers" — the same full-scan intent as the
        // sibling existing_sensitivity_by_lineage (its own file). Without an explicit
        // limit the recall scan caps at the candidate floor (256), silently
        // truncating estates with more than 256 drawers and causing
        // written-vs-updated misclassification for drawers #257+. trace_limit
        // None: not a reward-cycle caller.
        // HydrationLevel::Full: required to populate drawer.content for the
        // content-idempotent check. Structured would leave content
        // blank, making every re-import appear changed.
        //
        // Security (all-tier scan): the scan must cover ALL active
        // (non-tombstoned) drawers regardless of confirmation state or sensitivity
        // tier. An Unconfirmed-only filter would leave confirmed, restricted, and
        // secret lineages invisible to the collision guard — a hostile vault note
        // claiming one of those lineage IDs with different content would bypass
        // the guard and poison that lineage. The sensitivity ceiling is lifted to
        // Secret the same way existing_sensitivity_by_lineage does. This
        // is an internal integrity guard only: lineage IDs and content hashes are
        // read locally for collision detection and never leave this function.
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
            hydration_level: HydrationLevel::Full,
            limit: Some(10_000_000),
            ordering: Ordering::ByEventTimeDesc,
            as_of: None,
            trace_limit: None,
        };
        let drawers: Vec<locus_kit::drawer::Drawer> = coordinator
            .recall(handle, frame, now)
            .map_err(verb_dispatch_failure)?;

        let node_names = crate::drawer_mapping::resolve_drawer_node_names(
            coordinator, handle, &drawers,
        );

        let mut lineage_ids: HashSet<Uuid> = HashSet::new();
        let mut wings: HashSet<String> = HashSet::new();
        let mut content_by_lineage: std::collections::HashMap<Uuid, String> =
            std::collections::HashMap::new();
        // stable_source_key_by_lineage: the vault path ("<wing>/<room>/<slug>")
        // the export would assign to each drawer. Used by the lineage-hijack guard
        // (path-identity discriminator) to distinguish a legitimate round-trip edit
        // (same file, same path) from a hostile note at a different path claiming
        // the victim's moot_id. Computed from current estate content and node-tree
        // names — same inputs the export uses — so this key exactly matches the
        // stable_source_key a note carries when it returns from an export.
        // First-seen wins (matches the content_by_lineage policy above).
        let mut stable_source_key_by_lineage: std::collections::HashMap<Uuid, String> =
            std::collections::HashMap::new();
        for d in drawers {
            lineage_ids.insert(d.lineage_id);
            // Wing and room resolved from the node tree via parent_node_id.
            if let Some((wing, room)) = node_names.get(&d.parent_node_id) {
                wings.insert(wing.clone());
                // Compute the vault path the export would use for this drawer so
                // the hijack guard can compare against the incoming note's path.
                stable_source_key_by_lineage
                    .entry(d.lineage_id)
                    .or_insert_with(|| {
                        let slug = DrawerMapping::slug(&d.content, &d.lineage_id.to_string());
                        format!("{}/{}/{}", wing, room, slug)
                    });
            }
            // Store the first-seen content for each lineage_id. When multiple
            // rows share a lineage (supersession race), any content match
            // prevents an unnecessary supersession — conservative is correct.
            content_by_lineage.entry(d.lineage_id).or_insert(d.content);
        }
        Ok((lineage_ids, wings, content_by_lineage, stable_source_key_by_lineage))
    }
}
