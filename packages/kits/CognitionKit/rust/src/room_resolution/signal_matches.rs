use std::collections::HashMap;


use genius_locus_kit::signal_read::SignalReadResult;


use crate::precise_recall::PreciseMatch;

use super::room::room;

/// Projects a selected-signal read to `PreciseMatch` rows. Only a `"sources"`
/// result yields rows; the item's `room` is a raw parent node id and is
/// replaced by its display name (`""` when unknown). A selected-signal item
/// carries no drawer and no recall hit, so no row carries an event time or a
/// span hit. The `SignalReadResult` itself is left untouched.
pub(crate) fn signal_matches(
    result: &SignalReadResult,
    node_names: &HashMap<String, (String, String)>,
) -> Vec<PreciseMatch> {
    if result.result_kind != "sources" {
        return Vec::new();
    }
    result
        .items
        .iter()
        .map(|item| PreciseMatch {
            id: item.id.clone(),
            room: room(Some(&item.room), node_names),
            content: item.content.clone(),
            score: item.score,
            event_time: None,
            span_hit: None,
        })
        .collect()
}
