// lattice_anchor/enrichment_status.rs
//
// The `EnrichmentStatus` enum.

/// Enrichment status values for bits 36-41 of the provenance
/// column. Mirrors cookbook section 2.5.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum EnrichmentStatus {
    /// The drawer has not been processed by the enrichment
    /// pipeline yet.
    None = 0,

    /// UDC resolved; Q-ID resolution pending (the resolver did
    /// not find a confident match and the maintenance daemon
    /// should retry).
    QidPending = 1,

    /// UDC and Q-ID both resolved.
    QidCompleted = 2,

    /// Q-ID resolved and the Wikidata subclass closure has been
    /// cached for graph-distance queries.
    ClosureCached = 3,

    /// Deterministic re-inference could not resolve the Q-ID and the
    /// maintenance daemon filed an enrichment proposal for human/agent
    /// review. A terminal "in workflow" state, NOT passive pending: the
    /// daemon's `qid_pending` retry scan does not re-pick these rows.
    /// Proposal acceptance flips the row to `QidCompleted` (cookbook §2.5).
    QidProposed = 4,
}
