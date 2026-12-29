//! `MaxSimHit`: one document's MaxSim result.

// MARK: - MaxSimHit

/// One document's MaxSim result.
///
/// `score` is the integer MaxSim value: Σ_{q ∈ Q}(256 − min_{d ∈ D} hamming(q,d)).
/// Range: [0, 256 × |Q|].
///
/// Results are ordered (score DESC, item_id ASC) per §3.C rule 5.
/// Equal scores are broken by item_id ascending — the smaller item_id wins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MaxSimHit {
    /// Document identifier. Matches the key in the documents map.
    pub item_id: String,
    /// Integer MaxSim score. Larger = more relevant.
    ///
    /// Maximum: 256 × |Q| (all query tokens at Hamming distance 0).
    /// Minimum: 0 (all query tokens at Hamming distance 256 from every doc token).
    pub score: u32,
}

impl MaxSimHit {
    /// Designated constructor.
    pub fn new(item_id: impl Into<String>, score: u32) -> Self {
        MaxSimHit { item_id: item_id.into(), score }
    }
}
