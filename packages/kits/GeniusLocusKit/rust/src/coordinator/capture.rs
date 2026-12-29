//! `EstateCoordinator::capture`: File a new drawer into the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - capture

    /// File a new drawer into the estate addressed by `handle`. `now` is explicit
    /// per the Rust substrate's determinism convention.
    ///
    /// Supply `now` as epoch milliseconds narrowed from seconds with
    /// `substrate_types::epoch_millis::epoch_millis_from_secs` (round to nearest).
    /// A caller that reads the duty census (`duty_debt_at`) from a seconds clock
    /// narrows its instant by the same rule; the first census of an open sets the
    /// census cursor to the last instant of the preceding millisecond.
    /// The store seeds the capture's audit HLC with `now`; its clock can retain a
    /// later physical time or advance the logical count. Truncating instead (with
    /// `as_millis()` or `(secs * 1000.0) as i64`) can place the audit event at or
    /// before the cursor, so the census skips the capture.
    pub fn capture(
        &self,
        handle: &EstateHandle,
        frame: CaptureFrame,
        now: i64,
    ) -> Result<Drawer, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        let drawer = estate
            .capture(frame, now)
            .map_err(|e| remap("capture", &uuid_to_str(&handle.estate_uuid), e))?;
        // SSC facts (contract sheet §6) ride every content write: written
        // right after the row lands and before any encode reads the column,
        // because the corpus adapter composes the BM25 document from it.
        // Every capture path (mode-aware, importers, seeding) funnels through
        // this verb, so this is the one door for the facts write.
        crate::intake::write_ssc_facts(estate, &drawer, now);
        self.fold_wing_lexicon_mutation(handle, None, Some(&drawer), now)
            .map_err(|e| VerbError::UnderlyingEstateFailure { verb: "capture".into(), reason: e.to_string() })?;
        Ok(drawer)
    }
}
