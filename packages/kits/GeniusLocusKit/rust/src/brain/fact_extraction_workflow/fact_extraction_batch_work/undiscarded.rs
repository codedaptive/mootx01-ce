// The batch's cancellation, and the record and retry of staged results whose
// discard failed.

use super::FactExtractionBatchWork;
use crate::brain::fact_extraction_workflow::{failure, stamp, undiscarded_job_id, undiscarded_stream};
use crate::coordinator::GeniusLocusKitError;

impl FactExtractionBatchWork {
    /// The batch's cancellation flag. Cancelling it stops the batch before its
    /// next retried discard, prefetch request's stage and source (a source
    /// whose extraction has begun finishes), and `run` returns
    /// `GeniusLocusKitError::Cancelled`.
    pub fn cancellation(&self) -> fact_extraction_kit::FactBatchCancellation { self.cancellation.clone() }

    pub(super) fn check_cancellation(&self) -> Result<(), GeniusLocusKitError> {
        if self.cancellation.is_cancelled() { Err(GeniusLocusKitError::Cancelled) } else { Ok(()) }
    }

    /// Installs the discard test seam (`DerivationStore::discard_fault`).
    #[cfg(test)]
    pub(crate) fn set_discard_fault(&mut self, fault: crate::derivations::DiscardFault) {
        self.derivations.discard_fault = Some(fault);
    }

    /// Records a staged result whose discard failed, for the next run's
    /// retry. Best effort: a record that cannot be written leaves the row as a
    /// failed discard always did, and never changes the attempt's outcome.
    pub(super) fn record_undiscarded(&self, result_id: &str, now: i64) {
        let _ = self.checkpoints.compare_and_swap(&undiscarded_job_id(result_id), &undiscarded_stream(), None,
            result_id.as_bytes(), stamp(now));
    }

    /// The retry of failed discards, the first work of every duty run. Each
    /// recorded result goes through `DerivationStore::discard_unaccepted`, so
    /// the same keep rules hold: a result an acceptance pointer or a filed fact
    /// names stays. The record goes once the discard completes, whether it
    /// removed the row or kept it; a discard that fails again keeps the record
    /// for the next run. Every record is tried on every run, so a record whose
    /// discard keeps failing never holds back the others; a failed discard is
    /// rare (a storage fault), so the set stays small. Only results this duty
    /// staged are recorded, so the retry never touches an attempt record or a
    /// peer's result.
    pub(super) fn retry_undiscarded_results(&self) -> Result<(), GeniusLocusKitError> {
        for payload in self.checkpoints.payloads(&undiscarded_stream()).map_err(failure)? {
            self.check_cancellation()?;
            let Ok(result_id) = String::from_utf8(payload) else { continue };
            if self.derivations.discard_unaccepted(&result_id).is_err() { continue; }
            self.checkpoints.delete(&undiscarded_job_id(&result_id), &undiscarded_stream()).map_err(failure)?;
        }
        Ok(())
    }
}
