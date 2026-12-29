use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Seal the success audit event produced by `expunge(seal_audit: false)`.
    ///
    /// Called by the GLK orchestration path after the cross-kit vector delete
    /// (step 2) succeeds. The event was produced in step 1 but held unsealed
    /// until the full expunge completed, per the §B-2a audit ordering invariant.
    pub fn seal_expunge_audit(
        &self,
        event: &substrate_lib::verbs::AuditEvent,
    ) -> Result<(), LocusKitError> {
        self.store.seal_expunge_audit(event)
    }

    /// Seal an "expungeOrphan" audit event when step 2 (cross-kit vector
    /// delete) failed after step 1 (storage expunge) already committed.
    ///
    /// Records the partial expunge honestly: the row is tombstoned and content
    /// is zeroed, but the vector embedding was NOT removed. The substrate verb
    /// string `"expungeOrphan"` maps to `UnifiedAuditVerb::Expunge` in the
    /// unified log, so downstream consumers see the storage-level expunge.
    ///
    /// Returns `Err` when the underlying store cannot write the orphan audit
    /// event (double-failure: step-2 vector delete already failed). The GLK
    /// coordinator folds this error into the returned `CrossKitVectorDeleteFailed`
    /// reason string so callers learn both failures from a single typed error.
    pub fn seal_expunge_orphan_audit(
        &self,
        row_id: &str,
        success_event: &substrate_lib::verbs::AuditEvent,
        now: i64,
    ) -> Result<(), LocusKitError> {
        // Test seam: force a one-shot orphan-seal failure to exercise the
        // double-failure path in the GLK coordinator without needing a
        // genuinely-broken store. Compiled out in production builds.
        #[cfg(any(test, feature = "test-seams"))]
        if self.take_test_force_orphan_seal_error() {
            return Err(LocusKitError::InvalidContent(
                "forced orphan-seal failure".to_string(),
            ));
        }

        let changed_by = self
            .store
            .read_manifest()
            .map(|m| m.owner_identifier)
            .unwrap_or_default();
        let changed_by = if changed_by.is_empty() {
            "estate".to_string()
        } else {
            changed_by
        };
        self.store
            .seal_expunge_orphan_audit(row_id, success_event, &changed_by, now)
    }

    /// Seal a synthetic `"expungeOrphan"` audit event for use by the
    /// expunge integrity sweep.
    ///
    /// Unlike `seal_expunge_orphan_audit` — which requires the original
    /// step-1 gate event (held in memory, lost on crash) — this path
    /// reads the drawer's current bitmaps and lattice anchor directly from
    /// the store to construct the event. The "before" bitmaps are
    /// approximated as the current (post-tombstone) state; this is
    /// acceptable for crash-recovery forensics where the pre-tombstone
    /// snapshot is unavailable.
    ///
    /// Called by `GLK::run_expunge_integrity_sweep` for each row in the
    /// orphan set (tombstoned without any expunge audit event).
    pub fn seal_expunge_orphan_audit_synthetic(
        &self,
        row_id: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        let changed_by = self
            .store
            .read_manifest()
            .map(|m| m.owner_identifier)
            .unwrap_or_default();
        let changed_by = if changed_by.is_empty() {
            "estate".to_string()
        } else {
            changed_by
        };
        self.store
            .seal_expunge_orphan_for_sweep(row_id, &changed_by, now)
    }

    // -----------------------------------------------------------------------
    // Integrity sweep query surface
    // -----------------------------------------------------------------------

    /// Tombstoned drawers that have no sealed "tombstone" or "expungeOrphan"
    /// audit event — the input set for `GLK::run_expunge_integrity_sweep`.
    ///
    /// A row is in this set when storage-expunge step 1 completed (tombstone
    /// written) but neither the success-audit (step 3) nor the orphan-audit
    /// (step-2-failure path) was sealed. This covers two root causes:
    ///
    ///   1. **Crash window**: the process crashed between step 1 and step 3.
    ///   2. **Double-failure**: both the step-2 vector delete and the
    ///      orphan-seal write failed; the row is tombstoned with no audit record.
    ///
    /// The GLK coordinator re-attempts the cross-kit delete for each returned
    /// row and seals the appropriate audit. The query is bounded because
    /// tombstoned rows are rare — each successful expunge removes one from this
    /// set permanently.
    pub fn tombstoned_rows_without_expunge_audit(
        &self,
    ) -> Result<Vec<crate::drawer::Drawer>, LocusKitError> {
        self.store.tombstoned_rows_without_expunge_audit()
    }
}
