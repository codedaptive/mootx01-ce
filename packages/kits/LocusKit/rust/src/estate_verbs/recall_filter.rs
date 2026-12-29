use crate::bitmap_evaluator::BitmapEvaluator;
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::filter::{HydrationLevel, RecallFrame};
use crate::estate_types::RowID;
use std::collections::HashSet;
use super::FrameFilteredDrawers;

impl Estate {
    /// FRAME-AWARE by-id load. Loads `ids` by row, then applies the frame's
    /// bitmap/structured/content filter chain (via `BitmapEvaluator`, the exact
    /// pipeline `recall` runs) so `admissible` is precisely the frame-filtered
    /// subset of `ids` — identical semantics to a `recall(frame)` scan
    /// intersected with `ids`, but as an O(candidates) by-id load.
    ///
    /// The requested hydration level is `frame.hydration_level`. The rows load
    /// through `DrawerStore::get_drawers_at` (one `IN` query per chunk of ids,
    /// each id once): at `Structured`/`BitmapOnly` without the body, at `Full`
    /// with it. A chain holding a content predicate loads at `Full` whatever the
    /// level, so the predicate is evaluated against the real body: the body is
    /// present before evaluation, never stripped ahead of it.
    ///
    /// `loaded_ids` reports every id whose row was returned by storage,
    /// regardless of the frame filter, so callers can gate a drop on load
    /// success: an id that loaded but is absent from `admissible` failed the
    /// frame filter (drop it); an id absent from `loaded_ids` did not load (a
    /// transient/partial read) and must be DEGRADED gracefully, never dropped.
    /// Tombstone exclusion is always enforced by `BitmapEvaluator` independent
    /// of the chain.
    ///
    /// A `BitmapOnly` frame's admissible rows carry no body even when a content
    /// predicate forced the `Full` load: the body is cleared AFTER evaluation
    /// (as the recall page-emission `hydrate` does). A caller that reads
    /// `content` from the result sets `frame.hydration_level = Full`.
    pub fn get_drawers_matching_frame(
        &self,
        ids: &[RowID],
        frame: &RecallFrame,
    ) -> Result<FrameFilteredDrawers, LocusKitError> {
        let loaded = self.store.get_drawers_at(ids, Self::frame_load_level(frame))?;
        let loaded_ids: HashSet<String> = loaded.iter().map(|d| d.id.clone()).collect();
        let node_names = self.resolve_node_names_for_drawers(&loaded);
        let evaluation = BitmapEvaluator::evaluate_result(frame, &loaded, self.store.as_ref(), &node_names)?;
        let withheld_by_sensitivity = evaluation.withheld_by_sensitivity;
        let mut admissible = evaluation.rows;
        if frame.hydration_level == HydrationLevel::BitmapOnly {
            for d in &mut admissible {
                d.content = String::new();
            }
        }
        Ok(FrameFilteredDrawers {
            admissible,
            loaded_ids,
            withheld_by_sensitivity,
        })
    }

    /// Hydrate exactly these IDs and count only default-sensitivity exclusions.
    /// Rejected rows and loaded IDs never leave LocusKit through this API.
    /// Loads through `DrawerStore::get_drawers_at` at `frame.hydration_level`,
    /// `Full` when the chain holds a content predicate, exactly as
    /// `get_drawers_matching_frame` does; a `BitmapOnly` frame's rows carry no
    /// body.
    pub fn hydrate_with_sensitivity_count(
        &self,
        ids: &[RowID],
        frame: &RecallFrame,
    ) -> Result<crate::bitmap_evaluator::BitmapEvaluationResult, LocusKitError> {
        let loaded = self.store.get_drawers_at(ids, Self::frame_load_level(frame))?;
        let node_names = self.resolve_node_names_for_drawers(&loaded);
        let mut result = BitmapEvaluator::evaluate_result(frame, &loaded, self.store.as_ref(), &node_names)?;
        if frame.hydration_level == HydrationLevel::BitmapOnly {
            for drawer in &mut result.rows { drawer.content.clear(); }
        }
        Ok(result)
    }

    /// The level a frame-aware by-id load reads at: `Full` when the frame's
    /// chain holds a content predicate (the substring match needs the body),
    /// otherwise the frame's own `hydration_level`.
    fn frame_load_level(frame: &RecallFrame) -> HydrationLevel {
        if BitmapEvaluator::chain_has_content_predicate(&frame.filter_chain) {
            HydrationLevel::Full
        } else {
            frame.hydration_level
        }
    }
}
