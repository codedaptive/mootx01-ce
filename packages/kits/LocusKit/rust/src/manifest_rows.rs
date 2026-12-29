//! Row access to the estate manifest (`manifest`, the key-value table LocusKit
//! owns) over a bare persistence-kit `Storage`, for a host that works on an
//! estate file without opening it as an `Estate`: `mootx01
//! upgrade` opens the database storage alone, inside the resident daemon's
//! pause, and a `DrawerStore` open would also populate the manifest defaults.
//!
//! Two operations: read the rows whose key a predicate accepts, and remove a
//! list of keys in one transaction. Values round-trip verbatim. A storage
//! without LocusKit's schema (no `manifest` table) reads empty and removes
//! nothing: the guard reads LocusKit's schema-version ledger
//! (`current_schema_version_for`), not the table. Per PersistenceKit's
//! contract for that call, an absent ledger reads 0 (LocusKit's schema not
//! applied), and any other failure of the version call on SQLite, PostgreSQL
//! and InMemory is an error, returned here as
//! `LocusKitError::Storage` and never read as 0. A conformer that
//! keeps no per-kit ledger answers with its global version (the trait
//! default). The manifest row reads and writes return their errors the same
//! way; none is taken for absence. Nothing here knows which keys mean
//! what; the caller names them (GeniusLocusKit's manifest preference fold is
//! the one caller).
//!
//! Precondition: the caller has opened LocusKit's declaration on `storage`
//! before calling, through `open`, or `open_existing(&schema::schema())` to
//! attach to an estate already at the current version. A row read or write
//! on a table not declared on that storage instance is refused, so a call on
//! a storage whose ledger holds LocusKit but whose instance never opened its
//! declaration fails with the refusal rather than reading empty.

mod exists;
mod remove;
mod table_name;
mod values;

pub use self::exists::exists;
pub use self::remove::remove;
pub use self::table_name::TABLE_NAME;
pub use self::values::values;
