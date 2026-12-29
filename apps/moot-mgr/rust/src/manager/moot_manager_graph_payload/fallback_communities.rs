use std::collections::BTreeMap;

use observer_sink::MetricRow;

use crate::api_payloads::GraphCommunityPayload;

/// Fallback community rollup from `community.assignment` (count-only).
pub(super) fn fallback_communities(
    latest: &BTreeMap<(String, String), MetricRow>,
) -> Vec<GraphCommunityPayload> {
    let mut communities: Vec<GraphCommunityPayload> = Vec::new();
    let mut comm_keys: Vec<&(String, String)> =
        latest.keys().filter(|k| k.1 == "community.assignment").collect();
    comm_keys.sort();
    for key in comm_keys {
        // Cap the untrusted metric value to prevent a crafted sample from
        // triggering an unbounded allocation loop. 10,000 community nodes is
        // a generous ceiling; legitimate graph analytics never approach it.
        let count = latest[key].value.round().clamp(0.0, 10_000.0) as i64;
        for _ in 0..count {
            communities.push(GraphCommunityPayload {
                id: communities.len() as i64,
                code: None,
                label: None,
                size: 0,
                stable_key: None, x: None, y: None, z: None,
                fold_count: None, representative_ids: None,
                classification_purity: None,
            });
        }
    }
    communities
}
