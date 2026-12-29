// EstateCatalogNames: every name the catalog and the estate layout use.

use moot_product_identity::storage as identity;

/// Every name the catalog and the estate layout use, in one place.
pub struct EstateCatalogNames;

impl EstateCatalogNames {
    /// The catalog file inside the configuration directory.
    pub const CATALOG_FILE: &'static str = identity::CATALOG_FILE;
    /// The folder under the configuration directory that is the default
    /// database location on first run.
    pub const DATABASES_FOLDER: &'static str = identity::DATABASES_FOLDER;
    /// The primary estate's name.
    pub const DEFAULT_ESTATE: &'static str = identity::DEFAULT_ESTATE_NAME;

    /// The files one estate owns, inside its directory.
    pub const MANIFEST: &'static str = "estate.json";
    pub const PID: &'static str = "estate.pid";
    pub const DATABASE: &'static str = identity::ESTATE_DATABASE_FILE;
    pub const DATABASE_WAL: &'static str = "estate.sqlite-wal";
    pub const DATABASE_SHM: &'static str = "estate.sqlite-shm";
    pub const QUEUE: &'static str = "estate.queue.sqlite";
    pub const QUEUE_WAL: &'static str = "estate.queue.sqlite-wal";
    pub const QUEUE_SHM: &'static str = "estate.queue.sqlite-shm";
    pub const VECTORS: &'static str = "estate.vectors.vec";
    pub const DRAIN_LEASE: &'static str = "encode.drain.lease";
    /// The pre-manifest plaintext marker. Not an owned file: `mootx01 upgrade`
    /// folds it into the manifest's `encryption` and deletes it.
    pub const LEGACY_ENCRYPTION_OPT_OUT: &'static str = "no-encrypt";
}
