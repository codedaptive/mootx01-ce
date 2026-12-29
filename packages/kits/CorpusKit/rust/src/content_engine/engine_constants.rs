// engine_constants.rs: the passage-key field separator and the feed-cursor row id; the five public constants live one per file in `engine_constants/` and are re-exported here.

mod claimed_lanes;
mod claims_consumer;
mod content_engine_index_version;
mod default_reembed_chunk_size;
mod write_transaction_records;

pub use claimed_lanes::CLAIMED_LANES;
pub use claims_consumer::CLAIMS_CONSUMER;
pub use content_engine_index_version::CONTENT_ENGINE_INDEX_VERSION;
pub use default_reembed_chunk_size::DEFAULT_REEMBED_CHUNK_SIZE;
pub use write_transaction_records::WRITE_TRANSACTION_RECORDS;

/// Field separator inside passage keys; validated content IDs cannot contain it.
pub(super) const INDEX_UNIT_KEY_SEPARATOR: char = '\u{1F}';

/// Reserved checkpoint row recording the last APPLIED feed cursor.
pub(crate) const FEED_CURSOR_ROW_ID: &str = "\u{1F}feed";
