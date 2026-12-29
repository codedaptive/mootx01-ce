//! Unit tests of `MaxSimScorer`: the shared helpers here, the tests in the
//! child modules.

use super::*;

// ── Helpers ──────────────────────────────────────────────────────────────

/// Build an Engram from an 8-bit value by placing the byte in the low
/// byte of block0. All other bits are zero.
///
/// Lets us write §3.E test vectors using 8-bit binary literals while working
/// with real 256-bit Engrams. The Hamming
/// distance between two such Engrams equals the 8-bit Hamming distance because
/// no bits outside the low byte are set.
fn e8(byte: u8) -> Engram {
    Engram::new(byte as u64, 0, 0, 0)
}

/// Build a `BTreeMap<String, Vec<Engram>>` from a vec of (key, token-vec) pairs.
fn docs(pairs: Vec<(&str, Vec<Engram>)>) -> BTreeMap<String, Vec<Engram>> {
    pairs.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

/// Naive double-loop MaxSim reference (independent of MaxSimScorer internals).
///
/// Returns Vec<MaxSimHit> sorted (score DESC, item_id ASC), truncated to k.
/// This is the oracle for the exactness cross-check (§4 harness notes).
fn naive_max_sim(
    query_tokens: &[Engram],
    documents: &BTreeMap<String, Vec<Engram>>,
    k: usize,
) -> Vec<MaxSimHit> {
    let mut results: Vec<MaxSimHit> = documents
        .iter()
        .map(|(item_id, doc_tokens)| {
            let mut doc_score: u32 = 0;
            for q in query_tokens {
                if doc_tokens.is_empty() { continue; }
                let min_dist = doc_tokens
                    .iter()
                    .map(|d| EngramLib::distance(q, d))
                    .min()
                    .unwrap();
                doc_score += 256 - min_dist;
            }
            MaxSimHit { item_id: item_id.clone(), score: doc_score }
        })
        .collect();
    results.sort_by(|a, b| b.score.cmp(&a.score).then(a.item_id.cmp(&b.item_id)));
    results.truncate(k);
    results
}

mod canonical_vectors;
mod edge_cases;
mod exactness;
