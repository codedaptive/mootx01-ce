use std::collections::HashMap;

use genius_locus_kit::recall::RecallHit;

use crate::precise_recall::PreciseMatch;

use super::hit_span;
use super::room::room;

/// Projects recall hits to `PreciseMatch` rows in hit order: the room is the
/// parent node's display name (`""` when there is no drawer or the node is
/// unknown), the content the drawer body (`""` without a drawer), the score the
/// fused `final_score`, the event time the drawer's, and the span hit
/// [`hit_span`]. Shaped (balanced and preset), similar and transcript recall
/// all project through here.
pub(crate) fn precise_matches(
    hits: &[RecallHit],
    node_names: &HashMap<String, (String, String)>,
) -> Vec<PreciseMatch> {
    hits.iter()
        .map(|hit| PreciseMatch {
            id: hit.id.clone(),
            room: room(hit.drawer.as_ref().map(|d| d.parent_node_id.as_str()), node_names),
            content: hit.drawer.as_ref().map(|d| d.content.clone()).unwrap_or_default(),
            score: f64::from(hit.score.final_score),
            event_time: hit.drawer.as_ref().map(|d| d.event_time),
            span_hit: hit_span(hit),
        })
        .collect()
}
