//! The production staging of every written temp: write, fsync, observed close.

use crate::{close_observed, stage_temp_with};

/// Stage `bytes` in a temp: write them all, fsync, and close with
/// `close_observed`, taking ownership of `file` so the close happens here and
/// its result is seen. The first error wins: a failed write or fsync is
/// returned even when the close then fails too, and a close error is returned
/// only after a write and fsync that succeeded. `write_all` loops on short
/// writes and retries EINTR. The file is closed before the caller publishes or
/// unlinks, so both act on a closed file on every platform with the bytes
/// already on disk.
///
/// The production staging of every write path that publishes a temp:
/// `create_key_file` (the key file), `write_backup_record` (the backup record)
/// and `repair_install_key` (the repair temp). Each passes it to its `_with`
/// body, where the tests inject a failing stage. It is `stage_temp_with` with
/// `close_observed` as the close.
pub fn stage_temp(file: std::fs::File, bytes: &[u8]) -> std::io::Result<()> {
    stage_temp_with(file, bytes, close_observed)
}
