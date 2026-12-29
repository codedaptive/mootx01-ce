// ingest_job.rs: `IngestJob`, the work item the corpus ingest queue carries.

use super::*;

/// The work item the corpus ingest queue carries: everything the drain needs to
/// ingest one source deterministically.
///
/// The corpus encodes under its own configured providers, so the payload carries only
/// `(source_id, text, captured_at)`. It has no estate UUID and no embedding-model tag, which are
/// orchestration concerns. The serde field names are the wire contract shared with the Swift
/// port (`sourceID`, `text`, `capturedAtISO8601`), so the JSON payload matches across ports.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct IngestJob {
    /// The stable source identifier (drawer id in the GLK context), used as
    /// `source_id` for `ingest` so BM25/vector hits hydrate back to it.
    #[serde(rename = "sourceID")]
    pub(super) source_id: String,
    /// The verbatim text to encode.
    pub(super) text: String,
    /// The capture instant, ISO8601. Passed back into `ingest(now_millis)` so
    /// vector filing timestamps reproduce capture time, not the drain time.
    #[serde(rename = "capturedAtISO8601")]
    pub(super) captured_at_iso8601: String,
}
