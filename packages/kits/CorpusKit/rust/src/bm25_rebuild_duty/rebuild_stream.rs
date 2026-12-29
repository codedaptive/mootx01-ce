use queuekit::{HLC, Job, JobId, QueueBackend, QueueError, QueueKit, StreamId};
use std::sync::LazyLock;

pub(super) static BM25_REBUILD_STREAM: LazyLock<StreamId> = LazyLock::new(|| StreamId("bm25-rebuild".into()));
static BM25_REBUILD_JOB_ID: LazyLock<JobId> = LazyLock::new(|| JobId(BM25_REBUILD_STREAM.0.clone()));

pub(super) fn send_if_needed<B: QueueBackend>(queue: &QueueKit<B>) {
    if let Err(error) = schedule(queue) {
        eprintln!("BM25 rebuild scheduling failed: {error:?}");
    }
}

fn schedule<B: QueueBackend>(queue: &QueueKit<B>) -> Result<(), QueueError> {
    let live = || queue.live_jobs(&BM25_REBUILD_STREAM)
        .map(|jobs| jobs.iter().any(|job| job.id == *BM25_REBUILD_JOB_ID));
    if live()? {
        return Ok(());
    }
    let job = Job {
        id: BM25_REBUILD_JOB_ID.clone(),
        stream_id: BM25_REBUILD_STREAM.clone(),
        submitted_at: HLC { physical_time: 0, logical_count: 0, node_id: 0 },
        priority: 50,
        payload: Vec::new(),
        extensions: Default::default(),
    };
    let mut retried = false;
    loop {
        while queue.purge_completed(&BM25_REBUILD_STREAM, i64::MAX, 256)? != 0 {}
        match queue.send(&job) {
            Err(QueueError::WriteFailed(cause)) if cause.starts_with("duplicate key in ") => {
                if live()? { return Ok(()); }
                if retried { return Err(QueueError::WriteFailed(cause)); }
                retried = true;
            }
            result => return result,
        }
    }
}
