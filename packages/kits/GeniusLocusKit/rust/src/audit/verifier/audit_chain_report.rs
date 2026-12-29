// audit/verifier/audit_chain_report.rs — the integrity report the chain
// verifier returns.

/// Integrity report for a unified audit log. Per NEURONKIT_SPEC § 9 C-4.
///
/// Timestamp fields are `i64` epoch-milliseconds (`HLC.physical_time` units).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AuditChainReport {
    /// True when every entry's stored id matches its recomputed content hash
    /// and HLC ordering is monotonic. False on the first violation.
    pub valid: bool,

    /// Number of entries the verifier walked.
    pub entry_count: usize,

    /// Physical time (epoch ms) of the earliest entry by HLC. `0` for an
    /// empty log, where there is no entry to date; the field is non-optional.
    pub first_entry_at_millis: i64,

    /// Physical time (epoch ms) of the latest entry by HLC. `0` for an empty
    /// log, as with `first_entry_at_millis`.
    pub last_entry_at_millis: i64,

    /// Physical time (epoch ms) of the first entry that failed integrity, or
    /// `None` when the chain is intact. Set together with `valid == false`
    /// (C-12).
    pub first_broken_at_millis: Option<i64>,
}
