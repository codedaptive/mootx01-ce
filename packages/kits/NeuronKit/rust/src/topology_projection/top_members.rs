// topology_projection/top_members.rs
//
// The `top_members` function.

use std::collections::HashMap;

pub(super) fn top_members(members: &[String], centrality: &HashMap<&str, f64>, count: usize) -> Vec<String> {
    let mut members = members.to_vec();
    members.sort_by(|a, b| {
        centrality
            .get(b.as_str())
            .unwrap_or(&0.0)
            .total_cmp(centrality.get(a.as_str()).unwrap_or(&0.0))
            .then_with(|| a.cmp(b))
    });
    members.truncate(count);
    members
}
