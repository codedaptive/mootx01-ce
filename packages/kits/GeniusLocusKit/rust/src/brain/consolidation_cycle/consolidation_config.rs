// brain/consolidation_cycle/consolidation_config.rs — the tunables of one
// consolidation sweep and their defaults.

/// Tunables for one consolidation sweep. Every value traces to a ratified
/// spec knob; placeholders are the ratified placeholders (D2/D7/D9) and are
/// expected to be tuned from aged-estate distributions before GA.
#[derive(Debug, Clone)]
pub struct ConsolidationConfig {
    /// D1/D2: capture-age gate in seconds — younger items never consolidate.
    pub minimum_age_seconds: i64,
    /// D1/D3: recall-quiet gate in seconds — items recalled within the
    /// window are hot and never consolidate. Clock = RecallTraceItem rows;
    /// trace ABSENCE reads as not-recently-recalled (the ratified
    /// semantics; the 30-day prune bounds the lookback).
    pub recall_quiet_seconds: i64,
    /// D4: Hamming ceiling. `None` derives per sweep from the measured
    /// pairwise distribution of the candidate sample (p10) — the spec
    /// forbids a blind a-priori radius; the shipped default is the
    /// DERIVATION, not a number.
    pub hamming_ceiling: Option<u32>,
    /// D5: minimum cluster size. Ratified at 3.
    pub minimum_cluster_size: usize,
    /// D7: clusters larger than this merge existing distillates instead of
    /// combining originals.
    pub large_cluster_fallback: usize,
    /// D8: vague-level cap. Ratified at 2.
    pub vague_level_cap: u8,
    /// D9: bounded sweep — max pool candidates examined per window.
    pub max_candidates_per_sweep: usize,
    /// Near-pair probe width per candidate.
    pub neighbor_probe_limit: usize,
}

impl Default for ConsolidationConfig {
    fn default() -> Self {
        ConsolidationConfig {
            minimum_age_seconds: 90 * 86_400,  // D2 placeholder X=90d
            recall_quiet_seconds: 30 * 86_400, // D2 placeholder Y=30d
            hamming_ceiling: None,             // D4: derive per sweep
            minimum_cluster_size: 3,           // D5 ratified
            large_cluster_fallback: 20,        // D7 placeholder
            vague_level_cap: 2,                // D8 ratified
            max_candidates_per_sweep: 500,     // D9 bound (placeholder)
            neighbor_probe_limit: 8,
        }
    }
}
