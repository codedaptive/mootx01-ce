//! The memory list's page, cursor and snapshot limits. One family of
//! constants of one purpose, so they share this file.

pub const MEMORY_LIST_DEFAULT_LIMIT: usize = 200;
pub const MEMORY_LIST_MAX_LIMIT: usize = 200;
pub const CURSOR_TTL_MILLIS: i64 = 10 * 60 * 1_000;
pub const CURSOR_MAX_PER_AUTHORIZATION: usize = 32;
pub const CURSOR_MAX_SERVER_WIDE: usize = 256;
pub const CURSOR_MAX_SERIALIZED_BYTES: usize = 16 * 1024 * 1024;
pub const SNAPSHOT_MAX_ROWS_PER_TABLE: usize = 250_000;
pub const SNAPSHOT_MAX_SERIALIZED_BYTES: usize = 128 * 1024 * 1024;
