//! Admission of an existing SQLite estate (PERSISTENCEKIT_SPEC B-35; rulings
//! S-228, S-285).
//!
//! `SqliteStorage::admit` opens an EXISTING estate file without creating it,
//! its parent directory or a key, classifies it under a shared lock, and
//! refuses every write until `activate`. Its close never checkpoints.
//!
//! `admit` is a concrete SQLite member. The ordinary constructor
//! (`SqliteStorage::new`) keeps its own setup steps and their order. It shares
//! its setup helpers with `admit`, the busy-timeout conversion among them:
//! every open converts the configured busy timeout through `busy_timeout_of`,
//! which clamps a value that is not a positive number, or is past `i32::MAX`
//! milliseconds, instead of panicking.
//!
//! Pre-SQL classification reads the connection's own open file through
//! `main_file_head` (`main_file_head.rs`): `sqlite3_file_control`
//! with `SQLITE_FCNTL_FILE_POINTER`, then the VFS `xFileSize` and `xRead`
//! methods. Opening and closing a second descriptor would release every POSIX
//! lock this process holds on the estate file (S-257).

mod admission_pass;
mod classify_under_shared_lock;
mod configure_held_connection;
mod file_backend_of;
mod file_state_through;
mod lift_admission_hold;
mod open_phase;
mod open_without_create;
mod refuse_before_open;
mod sqlite_estate_file_state;
mod sqlite_journal_format;
#[cfg(any(test, feature = "test-support"))]
mod sqlite_open_step;
mod sqlite_storage_activate_frozen;
mod sqlite_storage_activation;
mod sqlite_storage_admission;
mod wal_holds_nothing;
mod zero_length_main_beside_wal_data;

pub(super) use open_phase::OpenPhase;
pub use sqlite_estate_file_state::SqliteEstateFileState;
pub use sqlite_journal_format::SqliteJournalFormat;
#[cfg(any(test, feature = "test-support"))]
pub use sqlite_open_step::SqliteOpenStep;
