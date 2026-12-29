//! `EstateRegistry`'s public SQLite constructors.

use genius_locus_kit_migrations::MigrationChainReport;
use persistence_kit::EstateEncryptionConfig;

use crate::dispatch::wall_now;

use super::{EstateOpening, EstateRegistry};

impl EstateRegistry {
    /// Construct a registry with one SQLite-backed default estate at `path`.
    ///
    /// The database file is created if absent, or zero bytes with no non-empty
    /// `-wal` or `-journal` sibling, and any missing parent
    /// directories are created first (`classify_sqlite_estate`). Opens with WAL mode and a 5-second busy
    /// timeout so concurrent tool calls on the same estate serialize without instant
    /// failure.
    ///
    /// **Semantic recall lanes are wired** after `coord.open`: a `Corpus` and a
    /// `VectorStore` are constructed on the drawer store's own `SqliteStorage`
    /// (`store.storage()`, the one connection the estate uses) and registered with
    /// the coordinator.
    /// Idempotent across restarts: both constructors run schema migrations via
    /// the backend's `migrate` (idempotent upsert), so re-opening an existing
    /// database re-registers against already-migrated tables without data loss.
    ///
    /// A writable open also mounts the Corpus ingest queue and its drain worker
    /// eagerly (`wire_glk_substores`), so a persisted encode backlog resumes at open.
    /// A frozen open wires read-preserving and mounts neither. Impatient writes
    /// ingest inline into the Corpus.
    ///
    /// `owner` identifies the estate in log messages and audit records; use
    /// `DEFAULT_OWNER` (`"aria-mcp-default"`) for the production default estate.
    ///
    /// The store opens under `EstateEncryptionConfig::plaintext()`, whose key rule
    /// `new_sqlite_with` states.
    ///
    /// Returns the registry only; the migration report of the open is discarded.
    ///
    /// # Errors
    ///
    /// Returns `Err(String)` with a human-readable message if `SqliteDrawerStore`
    /// cannot open the path (bad path, permission denied, corrupt database), or
    /// if the semantic-recall wiring (Corpus/VectorStore construction) fails.
    /// The path is read by GeniusLocusKit's `sqlite_file` before anything is
    /// written: an absent path, or a zero-length file with no non-empty `-wal` or
    /// `-journal` sibling, is a new estate; a path it refuses (a new database whose
    /// parent directory still does not resolve, a bare file name's included, a
    /// symbolic link, a directory or another non-regular file) is refused as
    /// `aria-mcp: cannot open SQLite estate at {path:?}: {reason}`.
    /// An existing file is refused unless it is an estate whose
    /// stamp is the current estate format (`admit_existing_sqlite_estate`): the
    /// check runs before the store opens, on a
    /// storage that makes no write of its own and does not checkpoint on close, so a refused
    /// file keeps its main file and `-wal` bytes (SQLite's own read effects aside,
    /// as `admit_existing_sqlite_estate` says). A file with no schema ledger is
    /// refused as not an estate, or as predating the ledger when it has the
    /// `_storagekit_audit` table; the refusal names `mootx01 upgrade` for a
    /// pre-ledger, unstamped or older estate.
    /// The caller should print this to stderr and exit with a nonzero code.
    pub fn new_sqlite(path: &str, owner: &str) -> Result<Self, String> {
        // Boundary clock read: the store's open instant, and migration and recall wiring.
        let now_millis = wall_now();
        Self::open_sqlite(path, owner, EstateOpening::REGISTERED, EstateEncryptionConfig::plaintext(), false, now_millis)
            .map(|(registry, _report, _created)| registry)
    }

    /// Open a SQLite estate with the opening its catalog record decides
    /// (`EstateOpening::for_record`): federation and charter seeding for a
    /// registered estate, neither for a transient one. The estate-format check
    /// is `new_sqlite`'s: an existing file must be an estate carrying the current
    /// stamp.
    ///
    /// `encryption_config` is the at-rest configuration the store opens with: the
    /// one the caller resolved (GeniusLocusKit `EstateOpenPosture::resolve`), or
    /// `EstateEncryptionConfig::plaintext()` when it resolves none.
    /// - `plaintext()`: PersistenceKit keys a new or non-plaintext file from the
    ///   `db.key` beside it; an existing plaintext file opens plaintext.
    /// - `off()`: the store never loads a key and refuses a non-plaintext file.
    /// - a `FullDatabase` config: its key is used ahead of `db.key`.
    ///
    /// Returns the registry only; the migration report of the open is discarded.
    pub fn new_sqlite_with(
        path: &str,
        owner: &str,
        opening: EstateOpening,
        encryption_config: EstateEncryptionConfig,
    ) -> Result<Self, String> {
        Self::new_sqlite_with_created(path, owner, opening, encryption_config).map(|(registry, _created)| registry)
    }

    /// Open a SQLite estate for maintenance callers (e.g. `mootx01 upgrade`).
    ///
    /// Same open path as `new_sqlite` except that **default-wing seeding and default-minter
    /// registration are skipped**. Upgrade is a migration vehicle: it converges what
    /// already exists and must never create content. If a user deleted their default
    /// wings, a maintenance open must not silently recreate them.
    ///
    /// Semantic recall lanes (BM25 + vector) are still wired so corpus operations
    /// (`reindex_corpus`, the span-encode backfill) work correctly.
    ///
    /// `now_millis` is the instant the store opens at (a new estate's manifest
    /// stamp, the estate clock seed) and the recall wiring
    /// runs at (epoch milliseconds); the open reads no clock of its own. GeniusLocusKit's
    /// deferred room-rollup recovery (`EstateCoordinator::wire_corpus_on_encoded`)
    /// runs at that instant too: a non-frozen open of an estate whose
    /// `merkle_rollup_pending` meta is `1` recomputes the room roots at `now_millis`.
    pub fn new_sqlite_for_maintenance_with_report_at(
        path: &str,
        owner: &str,
        now_millis: i64,
    ) -> Result<(Self, MigrationChainReport), String> {
        Self::new_sqlite_for_maintenance_with(path, owner, EstateOpening::MAINTENANCE, now_millis)
    }
}
