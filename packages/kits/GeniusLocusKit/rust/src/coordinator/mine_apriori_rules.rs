//! `EstateCoordinator::MAX_APRIORI_AUDIT_ENTRIES`: Hard ceiling on the number of audit entries
//! materialized for Apriori mining.
//! `EstateCoordinator::mine_apriori_rules`: Mine multi-antecedent Apriori association rules from
//! the estate's audit log.

use super::*;

impl EstateCoordinator {
    // MARK: - mine_apriori_rules

    /// Hard ceiling on the number of audit entries materialized for Apriori
    /// mining. `ordered_entries()` is HLC-ascending; we take the most-recent
    /// MAX_APRIORI_AUDIT_ENTRIES entries (the tail of the sorted Vec).
    ///
    /// Rationale for 50,000:
    ///   - Each UnifiedAuditEntry is ~150–200 bytes. 50,000 entries ≈ 10 MB
    ///     of raw Vec allocation before Apriori work, well within a
    ///     single-call memory budget for a local server.
    ///   - A real human-driven estate producing 10 mutations per drawer
    ///     at 1,000 drawers yields ~10,000 entries — safely under the cap.
    ///   - Automated/adversarial loads that replay unbounded lifetime history
    ///     are bounded to the most-recent 50,000 events, keeping mining
    ///     latency and allocation predictable regardless of estate age.
    ///   - Apriori's RowAttributeView layer applies last-HLC-wins deduplication
    ///     per (tier, row, field), so the effective row count is much smaller
    ///     than 50,000 in practice; the cap is a materialization guard, not
    ///     an accuracy floor.
    pub(super) const MAX_APRIORI_AUDIT_ENTRIES: usize = 50_000;

    /// Mine multi-antecedent Apriori association rules from the estate's
    /// audit log.
    ///
    /// The log is replayed from the LocusKit audit trail via
    /// `feed_audit_log_from_estate` (the same read-only path `verify_audit_chain`
    /// uses), then each `UnifiedAuditEntry` is converted to `RowAuditEntry`:
    ///     - `.Null` → `RowAuditValue::Null` (dropped, no categorical content)
    ///     - `.Bitmap(v)` → `RowAuditValue::Bitmap(v)`
    ///     - `.Integer(n)` → `RowAuditValue::Integer(n)`
    ///     - `.StringValue` → `RowAuditValue::Null` (no canonical 6-bit encoding)
    ///     - `.Bytes` → `RowAuditValue::Null` (no canonical 6-bit encoding)
    ///
    /// `RowAttributeView::from` then decomposes each entry into per-field-path
    /// `Item` attributes using last-HLC-wins deduplication per (tier, row, field).
    ///
    /// - Returns rules sorted by lift DESC, confidence DESC, evidence_count DESC.
    pub fn mine_apriori_rules(
        &self,
        handle: &EstateHandle,
        thresholds: substrate_ml::apriori_mining::AprioriThresholds,
    ) -> Result<Vec<substrate_ml::apriori_mining::AprioriRule>, VerbDispatchError> {
        self.mine_apriori_rules_with_limit(handle, thresholds, Self::MAX_APRIORI_AUDIT_ENTRIES)
    }
}
