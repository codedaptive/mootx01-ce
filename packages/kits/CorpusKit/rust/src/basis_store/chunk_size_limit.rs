// chunk_size_limit.rs: `CHUNK_SIZE_LIMIT`, the default per-part byte ceiling.

/// Maximum bytes per storage part. 256 MB keeps each SQLite bind well
/// below the 1 GB SQLITE_LIMIT_LENGTH ceiling even after WAL overhead.
/// Overridden via `with_chunk_limit` for test seaming (pass a small value
/// to exercise the multi-part path without allocating a real 256 MB blob).
pub const CHUNK_SIZE_LIMIT: usize = 256 * 1024 * 1024;
