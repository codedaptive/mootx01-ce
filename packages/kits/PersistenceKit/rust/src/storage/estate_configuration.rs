//! `EstateConfiguration`: everything one estate's storage is opened with.

use super::{BackendConfiguration, NovelTokenTaggerChoice, ResidencyHint, SqliteSynchronous, SqliteTempStore};
use crate::cache_config::EstateCacheConfig;
use crate::encryption::EstateEncryptionConfig;

#[derive(Debug, Clone)]
pub struct EstateConfiguration {
    /// An ID the callers above the storage read; no backend reads it.
    /// Its readers: `queue_sibling` derives the sibling's ID from it, and
    /// GeniusLocusKit's preference table falls back to it as the audit
    /// estate ID when none is given. On PostgreSQL it is not the estate's
    /// identity: one database is one estate, its tables live in the fixed
    /// `postgres::ESTATE_SCHEMA_NAME` schema, the estate manifest's
    /// `estate_uuid` is its identity, and any estate ID opens the same data.
    /// A caller may mint a new one on every open.
    pub estate_id: uuid::Uuid,
    pub backend: BackendConfiguration,
    /// At-rest encryption configuration for this estate. Defaults
    /// to `EstateEncryptionConfig::plaintext()`, under which no crypto runs on any path.
    pub encryption_config: EstateEncryptionConfig,
    /// Cache configuration for this estate. Defaults
    /// to `EstateCacheConfig::disabled()`; a disabled cache passes every read through.
    pub cache_config: EstateCacheConfig,
    /// Novel-token tagger choice for this estate (Layer-2a). Defaults
    /// to `NovelTokenTaggerChoice::Hmm` — the deterministic, cross-platform
    /// baseline. `NlTagger` is a stored schema-parity field only on Rust;
    /// the Rust tagging path falls back to HMM because NaturalLanguage is absent.
    /// On Rust, constructing a configuration with `NlTagger` via
    /// `new_with_tagger` returns an error (fail-closed).
    pub novel_token_tagger: NovelTokenTaggerChoice,
    /// Controls whether kits hold computed indexes in heap between queries
    /// (RamResident, the default) or load from the durable store on demand
    /// (DiskBacked).
    pub residency_hint: ResidencyHint,
    /// Where a SQLite open keeps the backup copy of the install key
    /// (`load_install_key` writes one when absent; ruling R-40).
    /// `None` is the product location, `InstallKeyBackup::platform_default()`
    /// ($HOME/.mootx01-key-backup, or the registry on Windows). A test or
    /// harness that makes keys in a scratch directory sets a backup inside it
    /// (`with_install_key_backup`), or the open writes a record into the
    /// user's home. Rust-only: this port keeps install keys in `db.key`, not in a platform keychain.
    pub install_key_backup: Option<estate_encryption::InstallKeyBackup>,
    /// The SQLite page-cache size each connection this configuration opens
    /// sets, passed verbatim to `PRAGMA cache_size`: a positive value is a
    /// number of pages, a negative value a size in KiB. `None` issues no
    /// PRAGMA, so the connection keeps SQLite's default. SQLite backend
    /// only; the other backends ignore it.
    pub sqlite_cache_size: Option<i64>,
    /// Where each SQLite connection this configuration opens keeps its
    /// temporary tables and indexes (`SqliteTempStore`). `SqliteDefault`
    /// issues no PRAGMA. SQLite backend only; the other backends ignore it.
    pub sqlite_temp_store: SqliteTempStore,
    pub(crate) sqlite_synchronous: SqliteSynchronous,
}
