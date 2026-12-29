use super::{CorpusProviderTrainDuty, STREAM};
use crate::error::CorpusKitResult;
use crate::store_unavailable::store_unavailable;
use crate::CorpusContentEngine;
use queuekit::ObservationStatus;
use std::time::Duration;

impl CorpusContentEngine {
    /// Run one queued provider reconciliation, or return false when none is pending.
    /// A failure releases the claim so another pass can resume committed work.
    pub fn run_provider_train_duty(&self, now_millis: i64) -> CorpusKitResult<bool> {
        let queue = CorpusProviderTrainDuty::mount(self.storage_ref())?.queue;
        // Queue telemetry takes seconds, whereas the training writes take milliseconds.
        let seconds = Duration::from_millis(now_millis.unsigned_abs()).as_secs_f64();
        let Some((job, session)) = queue
            .drain_for_stream(&STREAM, 1, if now_millis < 0 { -seconds } else { seconds })
            .map_err(|e| store_unavailable("provider train claim", e))?.pop()
        else {
            return Ok(false);
        };
        let result = self.train_and_attest_providers(now_millis).and_then(|()| {
            queue.reply(&job.id, ObservationStatus::Done, Vec::new())
                .map_err(|e| store_unavailable("provider train completion", e))
        });
        if let Err(error) = result {
            queue.release(&job.id, &session).map_err(|e| store_unavailable("provider train release", e))?;
            return Err(error);
        }
        Ok(true)
    }
}
