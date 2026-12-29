//! G3: S-195's database states, read before any store opens
//! (`estate_database_classifier`; GENIUSLOCUSKIT_SPEC B-17).
//!
//! - `classify` on a never-opened InMemory storage is `New`, and the read
//!   leaves the ledger absent; after a LocusKit store opened on it with no
//!   stamp it is `MigrationRequired`; a stamp reads back as `Stamped`.
//! - `sqlite_file` mints a token only for an absent path or a zero-length
//!   regular file. A non-empty regular file is `None` (open it and call
//!   `classify_existing_sqlite`). A directory, any symbolic link (to a
//!   directory, to a regular file, or dangling) and an unsearchable parent
//!   are refused as `Storage`, with no token and nothing written.
//! - `classify_existing_sqlite`: a non-empty file with no ledger is
//!   `NotAnEstate` (S-234 R-1); an estate with no stamp is `MigrationRequired`.
//! - A failed catalog read is `Storage`, never `New`.
//!
//! The Swift twin is Tests/GeniusLocusKitTests/EstateDatabaseClassifierTests.swift.

mod f1_ledger_absent;
mod in_memory;
#[cfg(unix)]
mod links;
mod sqlite_files;
mod support;

pub(crate) use support::SqliteConfiguredMemoryStorage;
