//! S-195's states of an estate database, read before any store opens on it.
//!
//! A creation stamp is only for a NEW database (S-195 item 1, S-213). "New"
//! means EMPTY (S-234 R-1): on SQLite, only an absent path or a zero-length regular
//! file (R-38, decided by `sqlite_file` on the path before any storage is
//! built); on PostgreSQL and InMemory, a storage with no tables at all
//! (PersistenceKit `Storage::has_no_tables`). `classify` never answers `New`
//! for a SQLite storage: building one already opens the file and writes its
//! first page (S-518), so a storage cannot show that its file was new.
//! A database with tables and no PersistenceKit schema ledger is not an estate
//! and is refused, on every backend. The ledger is created by the first store
//! open (LocusKit's `DrawerStoreCore::new`), so both facts must be read before
//! that open; the stamp read after it cannot tell a new database from an
//! initialized one whose stamp row is missing (K-742).
//!
//! The proof is `NewEstateDatabase`, which only this module mints. Every
//! creation entry (`create_current_layout` in the migration catalog, and
//! `EstateCoordinator::provision`) takes one; without it an unstamped database
//! is `MigrationRequired` and nothing is written. The token carries the
//! identity of the database it was minted for, and each creation entry
//! refuses a token whose identity is not its storage's.

mod classify;
mod classify_existing_sqlite;
mod estate_database_identity;
mod estate_database_state;
mod estate_database_state_display;
mod ledger_state;
mod new_estate_database;
mod sqlite_file;

pub use classify::classify;
pub use classify_existing_sqlite::classify_existing_sqlite;
pub use estate_database_state::EstateDatabaseState;
pub use new_estate_database::NewEstateDatabase;
pub use sqlite_file::sqlite_file;
