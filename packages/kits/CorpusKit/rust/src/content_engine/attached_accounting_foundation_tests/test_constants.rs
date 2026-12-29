// test_constants.rs: the shared constants: the fixed instant, the model ids and versions, the chunk id and the
// ingest-accounting table names.


pub(super) const NOW_MILLIS: i64 = 1_700_000_000_000;

pub(super) const MODEL_VERSION: &str = "1.1.0";

/// Registry id 0: the split layout (header plus one row per term), as RandomIndexing.
pub(super) const SPLIT_MODEL: &str = "random-indexing-v1";

/// Registry id 2: the single-blob layout, as LSA.
pub(super) const BLOB_MODEL: &str = "lsa-v1";

pub(super) const DOCUMENT_COUNT: usize = 12;

pub(super) const CHUNK_ID: &str = "0f0e0d0c-0b0a-4908-8706-050403020100";

pub(super) const WORK: &str = "corpus_ingest_work";

pub(super) const MODEL_WORK: &str = "corpus_ingest_model_work";

pub(super) const CHECKPOINTS: &str = "corpus_ingest_checkpoints";
