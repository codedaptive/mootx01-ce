//! The plaintext SQLite file magic.

/// The plaintext SQLite file magic: ASCII "SQLite format 3" plus the
/// terminating zero byte, 16 bytes. A SQLCipher database encrypts page 1
/// including this header, so its first 16 bytes never match.
pub const PLAINTEXT_SQLITE_MAGIC: [u8; 16] = *b"SQLite format 3\0";
