/// Attempts at a free temp name in `write_backup_record_file_seamed`. The
/// suffix is 64 random bits, so a collision is not expected; the bound keeps a
/// fault in the random source from looping forever.
///
/// Public at the crate root only under the test-only `test-seams` feature, for tests.
pub const BACKUP_TEMP_ATTEMPTS: u32 = 8;
