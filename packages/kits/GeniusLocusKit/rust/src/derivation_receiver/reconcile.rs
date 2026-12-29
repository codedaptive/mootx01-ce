//! `EstateCoordinator` reconcile pass over received rows, and the acceptance cursor rewind.

use crate::{EstateCoordinator, EstateHandle, EstateMountState, GeniusLocusKitError};
use crate::derivations::DerivationDisposition;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use queuekit::{HLC, JobId, StreamId};
use super::fields::text;
use super::{DerivationReceiverPolicies, DerivationReceiverReport, ReceiveError};

/// The acceptance cursor's checkpoint stream and job. Local to this device;
/// the checkpoint store never syncs.
pub(super) const DERIVATION_ACCEPTANCE_STREAM: &str = "p14-derivation-acceptance";
pub(super) const DERIVATION_ACCEPTANCE_CURSOR: &str = "cursor";

impl EstateCoordinator {
    /// Reconcile bounded received rows after a pull or open. A missing source,
    /// part, fact, canonical row or cited qualification receipt waits; delivery
    /// order never creates a partial accepted pointer.
    ///
    /// Each pass checks at most `limit` result rows after the acceptance cursor
    /// (checkpoint stream `p14-derivation-acceptance`, job `cursor`), in
    /// result-ID order, and moves the cursor to the last row it read, whatever
    /// that row's disposition. A pass that finds no row after the cursor writes
    /// an empty cursor, so the next pass starts again at the first row: the
    /// cursor laps the table. A waiting or refused row is therefore checked
    /// again once per lap, with no expiry, until a lap accepts it or finds it
    /// stale. An accepted row costs a few row reads to re-check (its result,
    /// the active fact-extractor recipe for a fact result, the source drawer,
    /// the work key's acceptance pointer and the result it names), then
    /// `Retained`, with no artifact or qualification-proof validation.
    /// `mootx01 upgrade` moves the cursor back to the first row
    /// (`rewind_derivation_acceptance`).
    ///
    /// # Errors
    /// In this order, as the Swift twin: `EstateQuiesced`'s text for a
    /// quiesced or draining estate (else the recall generation is bumped, as
    /// Swift `requireMounted` does); `invalid receiver limit` for a `limit`
    /// outside 1..=256, even on a stale handle; `estate not open` for a stale
    /// handle; then the text of a storage or acceptance failure.
    pub fn reconcile_derived_artifacts(&self, handle: &EstateHandle, limit: usize, now_millis: i64,
        policies: &DerivationReceiverPolicies) -> Result<DerivationReceiverReport,String> {
        if matches!(self.mount_state(handle), Some(EstateMountState::Quiesced | EstateMountState::Draining)) {
            return Err(GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid }.to_string());
        }
        self.bump_recall_generation(handle);
        if !(1..=256).contains(&limit) { return Err("invalid receiver limit".into()); }
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        let storage = self.storages.get(handle).cloned().ok_or("estate not open")?;
        let checkpoints = self.fact_checkpoints(handle).map_err(|e|e.to_string())?;
        let stream = StreamId(DERIVATION_ACCEPTANCE_STREAM.into()); let job = JobId(DERIVATION_ACCEPTANCE_CURSOR.into());
        let prior = checkpoints.read(&job,&stream).map_err(|e|e.to_string())?;
        let after = prior.as_deref().and_then(|b|std::str::from_utf8(b).ok()).filter(|s|!s.is_empty());
        let predicate = after.map(|id|StoragePredicate::Gt(Column::new("derivation_results","id"),TypedValue::Text(id.into())));
        let rows = storage.row_store().query("derivation_results",predicate.as_ref(),
            &[persistence_kit::OrderClause::ascending(Column::new("derivation_results","id"))],Some(limit),None)
            .map_err(|e|e.to_string())?;
        let mut report = DerivationReceiverReport::default();
        for row in &rows {
            let Some(id) = text(row,"id") else { report.invalid += 1; continue; };
            // A row this device cannot read as a valid derivation (a corrupt
            // envelope, artifact or acceptance pointer) is counted invalid and
            // the pass moves on, so the cursor passes it; any other error (a
            // storage failure, or a LocusKit error other than the audit gate's
            // refusal of a fact refresh, which is `Refused`) ends the pass.
            let disposition = match self.accept_received(handle,id,policies,now_millis,true) {
                Ok(disposition) => disposition,
                Err(ReceiveError::Invalid(_)) => { report.invalid += 1; report.scanned += 1; continue; }
                Err(ReceiveError::Failure(error)) => return Err(error),
            };
            report.scanned += 1;
            match disposition { DerivationDisposition::Accepted => report.accepted += 1,
                DerivationDisposition::Waiting => report.waiting += 1,
                DerivationDisposition::Stale => report.stale += 1,
                DerivationDisposition::Refused => report.refused += 1,
                DerivationDisposition::Invalid => report.invalid += 1,
                DerivationDisposition::Retained | DerivationDisposition::Ready => report.retained += 1 }
        }
        let next = rows.last().and_then(|row|text(row,"id")).unwrap_or("").as_bytes();
        checkpoints.compare_and_swap(&job,&stream,prior.as_deref(),next,
            HLC {physical_time:now_millis,logical_count:0,node_id:0}).map_err(|e|e.to_string())?;
        report.restored += self.restore_dangling_acceptances(handle,&storage,&checkpoints,limit,now_millis,policies)?;
        Ok(report)
    }

    /// Moves the acceptance cursor back to the first result row, so the next
    /// `reconcile_derived_artifacts` pass checks every received row again under
    /// this build's rules: a peer row refused by an earlier build is accepted
    /// once it validates. It rewinds to the start rather than to the first
    /// refused row because no disposition is recorded anywhere; the cursor
    /// holds only the last ID it read. It writes no content and changes no
    /// acceptance: an accepted row is `Retained` when it is checked again.
    /// Idempotent. `mootx01 upgrade` calls it in its derivation step. Returns
    /// whether a cursor was there to remove.
    ///
    /// # Errors
    /// In this order: `EstateQuiesced`'s text for a quiesced or draining
    /// estate (else the recall generation is bumped); `estate not open` for a
    /// stale handle; then the text of a checkpoint failure.
    pub fn rewind_derivation_acceptance(&self, handle: &EstateHandle) -> Result<bool,String> {
        if matches!(self.mount_state(handle), Some(EstateMountState::Quiesced | EstateMountState::Draining)) {
            return Err(GeniusLocusKitError::EstateQuiesced { estate_uuid: handle.estate_uuid }.to_string());
        }
        self.bump_recall_generation(handle);
        self.estate_for(handle).map_err(|_|"estate not open".to_string())?;
        self.fact_checkpoints(handle).map_err(|e|e.to_string())?
            .delete(&JobId(DERIVATION_ACCEPTANCE_CURSOR.into()),&StreamId(DERIVATION_ACCEPTANCE_STREAM.into()))
            .map_err(|e|e.to_string())
    }
}
