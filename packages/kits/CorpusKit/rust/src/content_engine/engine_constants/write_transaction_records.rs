// write_transaction_records.rs: `WRITE_TRANSACTION_RECORDS`, the records one durable batch write commits together.

/// Records one durable write of a whole-content batch commits together (`index_whole_content_batch`):
/// each slice is one storage transaction carrying its BM25 postings, vectors, coverage and
/// checkpoints. At about 10 KB of WAL per record (measured on a re-embed at 100,000 drawers) a slice
/// is about 20 MB, so one commit stays well under the bulk-write bound a re-embed runs in, and the log
/// never holds a whole 20,000-record chunk that no checkpoint can fold before it commits.
pub const WRITE_TRANSACTION_RECORDS: usize = 2_000;
