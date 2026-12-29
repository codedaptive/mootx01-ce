//! `lattice_snapshot`: the body of GET /api/lattice.

use std::collections::HashMap;

use crate::estate_registry::EstateRegistry;

use super::ReadSnapshot;

/// GET /api/lattice — active lattice addresses (UDC/MDCC codes) with drawer counts.
/// Groups non-tombstoned drawers by udc_code, omits empty-string and "000"
/// unclassified sentinels, sorted by count descending.
/// On store failure, returns HTTP 503 with an error field — NOT a fabricated
/// empty-200. A `200 {"addresses":[]}` on a read fault is indistinguishable
/// from a genuinely empty estate and would tell the client "no lattice" when
/// the truth is "could not read the lattice". A genuinely empty estate (read
/// succeeds, zero anchored drawers) still returns 200 with an empty array.
pub(crate) fn lattice_snapshot(registry: &EstateRegistry) -> ReadSnapshot {
    let drawers = match registry.default.store.all_drawers() {
        Ok(v) => v,
        Err(e) => {
            eprintln!("aria-mcp: GET /api/lattice all_drawers failed: {e}");
            // The byte literal Swift's HTTPServer.swift answers with, in its
            // written (unsorted) key order, so both ports send the same bytes.
            return ReadSnapshot {
                status: 503,
                body: br#"{"error":"lattice read failed","degraded":true}"#.to_vec(),
            };
        }
    };

    let mut counts: HashMap<String, usize> = HashMap::new();
    for d in drawers
        .iter()
        .filter(|d| d.tombstoned_at.is_none() && !d.udc_code.is_empty() && d.udc_code != "000")
    {
        *counts.entry(d.udc_code.clone()).or_insert(0) += 1;
    }

    // Sort by count desc, then code asc for determinism on ties.
    let mut entries: Vec<(String, usize)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let items: Vec<serde_json::Value> = entries
        .iter()
        .map(|(code, cnt)| serde_json::json!({"code": code, "count": cnt}))
        .collect();
    let body = serde_json::json!({"addresses": items});
    ReadSnapshot {
        status: 200,
        body: serde_json::to_vec(&body).unwrap_or_else(|_| br#"{"addresses":[]}"#.to_vec()),
    }
}
