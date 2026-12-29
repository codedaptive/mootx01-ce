// content_engine_index_version.rs: `CONTENT_ENGINE_INDEX_VERSION`, the engine/index layout version.

/// The engine/index layout version stamped into `corpus_index_state`. At this
/// version the index carries per-provider coverage rows, and attached-mode binary
/// rows are written for the DEFAULT slot only.
pub const CONTENT_ENGINE_INDEX_VERSION: i64 = 2;
