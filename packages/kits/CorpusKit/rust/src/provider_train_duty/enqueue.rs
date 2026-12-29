use super::{CorpusProviderTrainDuty, STREAM};
use crate::content::content_digest;
use crate::error::CorpusKitResult;
use crate::send_hlc::send_hlc;
use crate::store_unavailable::store_unavailable;
use queuekit::{Job, JobId, QueueError};
use substrate_types::hlc::HLCGenerator;

impl CorpusProviderTrainDuty {
    /// Pending and claimed markers both cover the generation across repeated opens.
    pub(crate) fn enqueue(&self, token: &str, now_millis: i64) -> CorpusKitResult<()> {
        let id = JobId(format!("provider-train:{}", content_digest(token)));
        let live = || self.queue.live_jobs(&STREAM)
            .map(|jobs| jobs.iter().any(|job| job.id == id))
            .map_err(|e| store_unavailable("provider train live jobs", e));
        if live()? {
            return Ok(());
        }
        let job = Job {
            id: id.clone(),
            stream_id: STREAM.clone(),
            // Markers do not advance the encode submission clock.
            submitted_at: send_hlc(&mut HLCGenerator::new(0), now_millis)?,
            priority: 50, // QueueKit's routine job priority.
            payload: Vec::new(),
            extensions: Default::default(),
        };
        let mut retried = false;
        loop {
            // A completed row still owns its key. Purge in bounded batches and
            // retry once if a competing sender completes between purge and send.
            while self.queue.purge_completed(&STREAM, i64::MAX, 128)
                .map_err(|e| store_unavailable("provider train purge", e))? > 0 {}
            match self.queue.send(&job) {
                Err(QueueError::WriteFailed(cause)) if cause.starts_with("duplicate key in ") => {
                    if live()? { return Ok(()); }
                    if retried { return Err(store_unavailable("provider train enqueue", cause)); }
                    retried = true;
                }
                result => return result.map_err(|e| store_unavailable("provider train enqueue", e)),
            }
        }
    }
}
