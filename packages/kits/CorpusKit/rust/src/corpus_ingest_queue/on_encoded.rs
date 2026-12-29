// on_encoded.rs: `OnEncoded`, the orchestrator coordination callback type.

/// The orchestrator coordination callback: invoked after a drained batch
/// finishes ingesting and before any terminal reply, with every decodable job's sourceID
/// and the pass's encode-end instant in epoch milliseconds, read once from the corpus's
/// drain clock after the batch ingest (S-521).
pub(crate) type OnEncoded = Box<dyn Fn(&[String], i64) + Send + Sync>;
