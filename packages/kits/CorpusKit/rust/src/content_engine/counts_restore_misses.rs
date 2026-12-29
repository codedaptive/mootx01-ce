// counts_restore_misses.rs: whether restoring a training job's maintained
// counts would miss (S-158), the read the training pass asks before it takes
// the counts path.
//
// Tests: rust/tests/counts_restore_miss_retrain_tests/.

use super::*;

impl CorpusContentEngine {
    /// Whether restoring this job's maintained counts would miss (S-158): no
    /// counts row under the job's key, the invalidation sentinel, or a counts
    /// frame from another codec version. The current frame is the
    /// `serialize_counts()` header of a fresh instance reconstructed from the
    /// job's factory basis blob, the same instance shape the counts path
    /// restores into. A read; it writes no marker, so the miss is re-detected on
    /// every attempt until a corpus-path publication writes the counts row.
    pub(super) fn counts_restore_misses(&self, job: &ProviderTrainingJob) -> CorpusKitResult<bool> {
        let current_frame = {
            let counts = self.slots[job.slot_index].counts.lock().map_err(|_| {
                CorpusKitError::StoreUnavailable("counts lock poisoned in restore-miss probe".into())
            })?;
            let state = counts.as_ref().ok_or_else(|| {
                CorpusKitError::StoreUnavailable(format!(
                    "counts accumulator absent for {} in restore-miss probe",
                    job.model_id
                ))
            })?;
            state
                .accumulator
                .reconstruct_trainable_basis(&job.fresh_basis_blob)?
                .serialize_counts()
        };
        self.counts_store
            .restore_misses(&job.model_id, &job.model_version, &current_frame)
    }
}
