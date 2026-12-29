//! `MaxSimScorer`: the Exact-A scorer and its per-document MaxSim helper.

use super::*;

// MARK: - MaxSimScorer

/// Exact-A binary ColBERT MaxSim scorer.
///
/// Computes `MaxSim(Q, D) = Σ_{q ∈ Q}(256 − min_{d ∈ D} hamming(q, d))`
/// exhaustively over every document supplied in the input set.
///
/// Scores must be bit-identical on the same inputs, as the four-way
/// conformance contract requires.
///
/// # Usage
/// ```ignore
/// use synapsekit::engine::max_sim::MaxSimScorer;
///
/// let scorer = MaxSimScorer::new();
/// let results = scorer.score(&query_tokens, &docs, 10);
/// ```
pub struct MaxSimScorer {
    // MaxSimScorer is stateless: each call goes straight to `EngramLib::distance`.
}

impl MaxSimScorer {
    /// Create a new scorer. Stateless; no allocation.
    pub fn new() -> Self {
        MaxSimScorer {}
    }

    /// Score every document against the query and return the top-k by MaxSim.
    ///
    /// Algorithm (Exact-A, retrieval algorithms reference §3.B):
    /// ```text
    /// for each document D, iterated in ascending item_id order:
    ///     score = 0
    ///     for each query token q ∈ Q (input order):
    ///         min_dist = min over d ∈ D of hamming(q, d)   // via EngramLib
    ///         score   += 256 − min_dist
    /// sort (score DESC, item_id ASC), return first k.
    /// ```
    ///
    /// All Hamming calls go through `EngramLib::distance`, which routes to
    /// SubstrateKernel — I-7 absolute. No XOR or popcount appears in this method.
    ///
    /// # Edge cases
    /// - `query_tokens` empty: every document scores 0; ordering is item_id ASC.
    /// - Document token slice empty: every query token contributes 0 (min over
    ///   empty set defined as 256; 256 − 256 = 0). Docs with no tokens score 0.
    /// - `k == 0`: returns empty Vec.
    /// - `documents` empty: returns empty Vec.
    ///
    /// # Parameters
    /// - `query_tokens`: Ordered slice of Engram token fingerprints for the query.
    /// - `documents`: Mapping from item_id to the document's Engram token slice.
    ///   Uses `BTreeMap` so iteration is always in ascending key order (§3.C rule 4).
    /// - `k`: Maximum results to return. Pass `usize::MAX` for the full ranked list.
    ///
    /// # Returns
    /// Up to `k` `MaxSimHit` values sorted (score DESC, item_id ASC).
    pub fn score(
        &self,
        query_tokens: &[Engram],
        documents: &BTreeMap<String, Vec<Engram>>,
        k: usize,
    ) -> Vec<MaxSimHit> {
        if k == 0 || documents.is_empty() {
            return Vec::new();
        }

        // BTreeMap iterates in ascending key order by contract (§3.C rule 4).
        // No additional sorting of keys is needed.
        let mut results: Vec<MaxSimHit> = documents
            .iter()
            .map(|(item_id, doc_tokens)| {
                let score = compute_max_sim(query_tokens, doc_tokens);
                MaxSimHit { item_id: item_id.clone(), score }
            })
            .collect();

        // Sort: score DESC primary, item_id ASC tiebreak (MaxSim's own rule).
        // Truncation to k happens after the total-order sort (§0.4 rule 4).
        results.sort_by(|a, b| {
            b.score.cmp(&a.score).then(a.item_id.cmp(&b.item_id))
        });

        results.truncate(k);
        results
    }
}

// MARK: - Private helpers

/// Compute MaxSim(Q, D) for a single document.
///
/// `MaxSim(Q, D) = Σ_{q ∈ Q} (256 − min_{d ∈ D} hamming(q, d))`
///
/// All Hamming distances are delegated to `EngramLib::distance`, which routes
/// through SubstrateKernel — I-7 absolute. No XOR or popcount appears here.
///
/// Empty `query_tokens` or empty `doc_tokens` → returns 0.
fn compute_max_sim(query_tokens: &[Engram], doc_tokens: &[Engram]) -> u32 {
    if query_tokens.is_empty() || doc_tokens.is_empty() {
        return 0;
    }

    let mut total_score: u32 = 0;

    for query_token in query_tokens {
        // Find the minimum Hamming distance from this query token to any
        // document token. I-7: all distance calls go through EngramLib.
        //
        // We do not care which document token achieved the minimum
        // (§3.C rule 2: min-ties are value-irrelevant for the score).
        let min_dist = doc_tokens
            .iter()
            .map(|d| EngramLib::distance(query_token, d))
            .min()
            .unwrap(); // safe: doc_tokens is non-empty (checked above)

        // Integer similarity contribution (§3.C rule 1, §0.2 integer-only).
        // 256 − min_dist is in [0, 256]; summing over |Q| tokens stays in u32.
        total_score += 256 - min_dist;
    }

    total_score
}
