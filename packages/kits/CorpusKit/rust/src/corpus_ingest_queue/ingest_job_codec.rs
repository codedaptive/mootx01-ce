// ingest_job_codec.rs: `impl IngestJob`, building an IngestJob and encoding it to and from a
// QueueKit `Job`.

use super::*;

impl IngestJob {
    /// Build an IngestJob from a source's fields. `now_millis` is the capture
    /// instant in milliseconds since epoch, encoded ISO8601 with fractional
    /// seconds so the sub-second instant round-trips exactly.
    pub(super) fn new(source_id: String, text: String, now_millis: i64) -> Self {
        IngestJob {
            source_id,
            text,
            captured_at_iso8601: millis_to_iso8601(now_millis),
        }
    }

    /// The capture instant in milliseconds since epoch, decoded back from
    /// `captured_at_iso8601`, or 0 (epoch) if the stored string is unparseable
    /// (defensive — a malformed timestamp must not crash the drain).
    pub(super) fn captured_at_millis(&self) -> i64 {
        iso8601_to_millis(&self.captured_at_iso8601).unwrap_or(0)
    }

    /// Encode this payload into a QueueKit `Job` ready to enqueue.
    pub(super) fn to_job(&self, stream_id: StreamId, submitted_at: HLC) -> Result<Job, serde_json::Error> {
        let payload = serde_json::to_vec(self)?;
        Ok(Job {
            id: JobId(generate_job_id()),
            stream_id,
            submitted_at,
            priority: 50,
            payload,
            extensions: serde_json::Map::new(),
        })
    }

    /// Decode an IngestJob back from a drained QueueKit `Job`.
    pub(super) fn from_job(job: &Job) -> Result<IngestJob, serde_json::Error> {
        serde_json::from_slice(&job.payload)
    }
}
