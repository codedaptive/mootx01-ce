// import_stream_id.rs: `import_stream_id`, the bulk-import stream id.

use super::*;

/// The bulk-import stream id. Same durable queue.sqlite, same job wire format,
/// DIFFERENT stream + DIFFERENT drainer: import jobs are claimed only by the
/// import drain worker, whose per-job work is `ingest_batch_import` (chunk +
/// BM25 only — no bootstrap train, no embed; the import cycle trains the basis
/// once and embeds once at the end via `Corpus::reindex`). Live captures stay on the `"encode"`
/// stream and drainer. Because the jobs
/// are durable queue rows, a crash mid-import cold-starts cleanly: on remount
/// the import worker reclaims the stream's orphaned in-flight rows and resumes.
pub(super) fn import_stream_id() -> StreamId {
    StreamId("import".to_string())
}
