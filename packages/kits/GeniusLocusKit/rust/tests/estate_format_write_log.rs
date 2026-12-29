//! Write-attempt recording and on-disk state for the estate-format admission tests.
//!
//! `CountingStorage` is a forwarding `Storage` decorator. Its instrumented
//! write calls (a schema open or migration, a rename of a ledger entry, a transaction,
//! a row, blob or audit write, a bulk-write or checkpoint bracket, maintenance,
//! a shard merge) are recorded in the `WriteLog` BEFORE forwarding to the real
//! backend. These attempts are recorded whether they succeed, fail, or have their
//! errors swallowed by the caller, including refusals caught with `let _ =` or
//! `try?`. `dataset_store` returns an unwrapped handle: operations through that
//! handle are not recorded.
//!
//! The log proves what the code ATTEMPTED. `DiskState` proves what reached the
//! files: the main database and its `-wal` are compared byte for byte, presence
//! included, and the directory listing is compared so a file moved aside or
//! created beside the estate shows up. The `-shm` file is excluded, because
//! SQLite writes reader marks into it on every read and a read-only check must
//! still compare equal.
//!
//! The migrations program loads this file by path, so each piece names its
//! file explicitly (a plain `mod` would resolve beside this file there).
// Each program uses only part of this module: the migrations program never
// names `WriteLog`, so its re-export is allowed to go unused there.
#![allow(dead_code, unused_imports)]

#[path = "estate_format_write_log/write_log.rs"]
mod write_log;
#[path = "estate_format_write_log/counting_storage.rs"]
mod counting_storage;
#[path = "estate_format_write_log/counting_transaction.rs"]
mod counting_transaction;
#[path = "estate_format_write_log/counting_rows.rs"]
mod counting_rows;
#[path = "estate_format_write_log/counting_blobs.rs"]
mod counting_blobs;
#[path = "estate_format_write_log/counting_audit.rs"]
mod counting_audit;
#[path = "estate_format_write_log/disk_state.rs"]
mod disk_state;

pub use counting_storage::CountingStorage;
pub use disk_state::{disk_state, DiskState};
pub use write_log::WriteLog;
