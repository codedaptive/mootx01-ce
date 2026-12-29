/// Enrichment status — QID resolution lifecycle. Lives in bits 36–41
/// of `provenance` (6 bits per cookbook §2.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum EnrichmentStatus {
    None = 0,
    QidPending = 1,
    QidCompleted = 2,
    ClosureCached = 3,
    /// Q-ID could not be resolved by deterministic re-inference and an
    /// enrichment proposal has been filed for human/agent review. A
    /// terminal "in workflow" state, NOT passive pending: the maintenance
    /// daemon's `qid_pending` scan does not re-pick these rows. Proposal
    /// acceptance moves the row to `QidCompleted` (cookbook §2.5;
    /// Q-ID-completion terminal workflow).
    QidProposed = 4,
    // raws 5–63 reserved
}
