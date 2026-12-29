use std::collections::HashMap;

use crate::api_payloads::GraphNodePayload;

use super::compact_node_arrays::CompactNodeArrays;

/// Build the parallel node arrays from the stored per-object nodes.
pub(super) fn compact_nodes(live_nodes: &[GraphNodePayload]) -> CompactNodeArrays {
    let node_count = live_nodes.len();
    let mut ids        = Vec::with_capacity(node_count);
    let mut community_id = Vec::with_capacity(node_count);
    let mut centrality  = Vec::with_capacity(node_count);
    let mut anomaly     = Vec::with_capacity(node_count);
    let mut created_ts  = Vec::with_capacity(node_count);
    // Sparse tombstone map: string(index) → ISO-8601 ts.
    let mut tombstoned: HashMap<String, String> = HashMap::new();
    // Build the id→index map for edge endpoint resolution.
    let mut id_to_idx: HashMap<String, usize> = HashMap::with_capacity(node_count);
    // Per-node classification-code dictionary: deduped, first-
    // seen order. code_to_index resolves a repeated code to its existing
    // dictionary slot in O(1) instead of re-appending it — this is what
    // keeps `codes` sized to the distinct-code count (~10^2) rather than
    // the node count (up to 50k), inside the existing 5 MB wire ceiling.
    // Codes cross this surface on the same basis as `/api/lattice`: a
    // classification code is a pure function of the pinned public FDC/UDC
    // frame, never memory content.
    let mut codes: Vec<String> = Vec::new();
    let mut code_to_index: HashMap<String, i64> = HashMap::new();
    let mut code_index: Vec<i64> = Vec::with_capacity(node_count);
    let mut positions = Vec::with_capacity(node_count * 3);
    let mut representatives = Vec::new();
    let has_complete_positions = !live_nodes.is_empty() && live_nodes.iter().all(|node| {
        node.x.is_some_and(f64::is_finite)
            && node.y.is_some_and(f64::is_finite)
            && node.z.is_some_and(f64::is_finite)
    });

    for (idx, n) in live_nodes.iter().enumerate() {
        id_to_idx.insert(n.id.clone(), idx);
        ids.push(n.id.clone());
        community_id.push(n.community_id);
        centrality.push(n.centrality);
        anomaly.push(n.anomaly);
        created_ts.push(n.created_ts.clone());
        if let Some(ts) = &n.tombstoned_ts {
            tombstoned.insert(idx.to_string(), ts.clone());
        }
        // Absent/empty udc_code → -1 sentinel (no code), never a dictionary entry.
        let code_idx: i64 = match n.udc_code.as_deref().filter(|c| !c.is_empty()) {
            Some(code) => {
                if let Some(&existing) = code_to_index.get(code) {
                    existing
                } else {
                    let new_idx = codes.len() as i64;
                    codes.push(code.to_string());
                    code_to_index.insert(code.to_string(), new_idx);
                    new_idx
                }
            }
            None => -1,
        };
        code_index.push(code_idx);
        let quantize = |value: Option<f64>| -> i16 {
            (value.unwrap_or(0.0).clamp(-1.0, 1.0) * 32_767.0).round() as i16
        };
        if has_complete_positions {
            positions.extend([quantize(n.x), quantize(n.y), quantize(n.z)]);
        }
        if n.representative { representatives.push(idx); }
    }

    CompactNodeArrays {
        ids,
        community_id,
        centrality,
        anomaly,
        created_ts,
        tombstoned,
        codes,
        code_index,
        positions,
        representatives,
        id_to_idx,
    }
}
