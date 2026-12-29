// brain/review_queue/review_queue_entry.rs — one proposed tunnel's
// review-queue ranking inputs.

/// One proposed tunnel's ranking inputs.
#[derive(Debug, Clone, PartialEq)]
pub struct ReviewQueueEntry {
    pub tunnel_id: String,
    /// Decline-matrix tier of the label family (1/2/3). Labels outside
    /// the families (`hunter: …`, foreign) rank in the weakest band
    /// (3): an unknown claim must never outrank a typed proof.
    pub tier: u8,
    /// Bit 15 — floats to the top of its tier band.
    pub contested: bool,
    /// `endorsement_weight` output.
    pub weight: f64,
    /// Canonical ISO-8601 recency key (lexicographic order IS
    /// chronological order for the canonical format): the latest ledger
    /// activity when model review happened, else the filing instant.
    pub recency_iso: String,
}
