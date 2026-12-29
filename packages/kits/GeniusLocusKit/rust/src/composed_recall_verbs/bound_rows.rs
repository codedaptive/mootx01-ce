// EstateCoordinator::bound_rows: the rows of ids the filter admits, as ComposedRows.

use std::collections::HashMap;

use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use crate::composed_recall_operators::ComposedRow;
use crate::coordinator::{remap, EstateCoordinator, VerbDispatchError};
use crate::handle::EstateHandle;

use super::ids::distinct_ids;

impl EstateCoordinator {
    /// The rows of `ids` the filter admits, as `ComposedRow`s, in the order of
    /// `ids` (a repeated id is read once). One frame-aware by-id load
    /// (`get_drawers_matching_frame`) with the frame `[filter]` at
    /// `Structured`, so the evaluator's defaults apply as on every recall
    /// (currently-believed rows, the default sensitivity ceiling); then one
    /// node-name read for the rows' wings and rooms. An `as_of` bound arrives
    /// as `Filter::EventBefore` inside `filter`.
    /// Each row's `event_time` is the drawer's epoch-ms event time floored to
    /// epoch seconds.
    pub fn bound_rows(
        &self,
        handle: &EstateHandle,
        ids: &[String],
        filter: &Filter,
    ) -> Result<Vec<ComposedRow>, VerbDispatchError> {
        if !self.registry().contains_key(handle) {
            return Err(VerbDispatchError::EstateNotOpen { estate_uuid: handle.estate_uuid });
        }
        let estate = self.estate_for_verb(handle)?;
        let ids = distinct_ids(ids);
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut frame = RecallFrame::new(vec![filter.clone()]);
        frame.hydration_level = HydrationLevel::Structured;
        let admissible = self.get_drawers_matching_frame(handle, &ids, &frame)?;
        let mut parents: Vec<String> = admissible.iter().map(|d| d.parent_node_id.clone()).collect();
        parents.sort();
        parents.dedup();
        let names = if parents.is_empty() {
            Default::default()
        } else {
            estate
                .resolve_drawer_node_names(&parents)
                .map_err(|e| VerbDispatchError::Verb(remap("boundRows", "", e)))?
        };
        let by_id: HashMap<String, &locus_kit::drawer::Drawer> =
            admissible.iter().map(|d| (d.id.to_lowercase(), d)).collect();
        Ok(ids
            .iter()
            .filter_map(|id| {
                let drawer = by_id.get(&id.to_lowercase())?;
                let (wing, room) = names.get(&drawer.parent_node_id).cloned().unwrap_or_default();
                Some(ComposedRow { id: drawer.id.clone(), event_time: drawer.event_time.div_euclid(1000), wing, room })
            })
            .collect())
    }
}
