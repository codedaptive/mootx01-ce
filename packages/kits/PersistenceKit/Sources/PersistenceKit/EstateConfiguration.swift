// EstateConfiguration.swift
//
// Estate configuration per the PersistenceKit storage surface (Q6).
// One configuration value per estate; opens one Storage instance.

import Foundation

public struct EstateConfiguration: Sendable {
    /// An ID the callers above the storage read; no backend reads it.
    /// Its readers: `queueSibling(filename:)` derives the sibling's ID from
    /// it, GeniusLocusKit uses it as the queue store ID, and
    /// `EstatePreferenceTable` falls back to it as the audit estate ID when
    /// none is given. On PostgreSQL it is not the estate's identity, and a
    /// caller may mint a new one on every open: one database is one estate
    /// (ruling R-10), the connection string names the estate, its tables
    /// live in the fixed schema `PostgreSQLStorage.estateSchemaName`, and the
    /// estate manifest's `estate_uuid` is its identity, so every open of a
    /// database reaches the same data whatever ID the configuration carries.
    public let estateID: UUID
    public let backend: BackendConfiguration
    /// At-rest encryption mode for this estate. Defaults
    /// to `.plaintext` so existing call sites are unchanged: a plaintext
    /// estate behaves exactly as before, with no crypto on any path.
    public let encryptionConfig: EstateEncryptionConfig
    /// Cache configuration for this estate. Defaults
    /// to `.disabled` so existing call sites are unchanged: a disabled-cache
    /// estate behaves exactly as before, with no cache on any path.
    public let cacheConfig: EstateCacheConfig
    /// Novel-token tagger choice for this estate. Defaults
    /// to `.hmm` — the deterministic, cross-platform baseline. Existing call
    /// sites that do not specify this parameter receive `.hmm`, which is the
    /// intended behavior: this field flips the estate-creation default from
    /// NLTagger (the old implicit Apple-only default) to HMM (the new explicit
    /// cross-platform default). Advanced Apple-only deployments may opt in to
    /// `.nlTagger` at creation time.
    ///
    /// This choice is fixed at creation; an existing estate cannot change it.
    /// See `NovelTokenTaggerChoice` for the full
    /// constraints, especially the federation-incompatibility note.
    public let novelTokenTagger: NovelTokenTaggerChoice

    /// Controls whether kits hold computed indexes in RAM between queries
    /// (`.ramResident`, the default) or load from the durable store on demand
    /// (`.diskBacked`). `.ramResident` builds the index once per model on first
    /// query and serves subsequent queries from heap, falling back to the table
    /// scan when the index is evicted (e.g. under memory pressure).
    /// `.diskBacked` skips the heap copy entirely and scans SQLite on every
    /// query, relying on the OS page cache for warm reads.
    public let residencyHint: ResidencyHint

    /// SQLite page-cache size for this estate's connections, passed verbatim to
    /// `PRAGMA cache_size`: positive is a number of pages, negative a size in
    /// KiB. `nil` (the default) issues no PRAGMA, so the engine's default
    /// applies. Only the SQLite backend reads it; other backends ignore it.
    public let sqliteCacheSize: Int?

    /// Where this estate's SQLite connections keep temporary tables and
    /// indices. `.sqliteDefault` (the default) issues no PRAGMA; `.memory`
    /// issues `PRAGMA temp_store = MEMORY`. Only the SQLite backend reads it;
    /// other backends ignore it.
    public let sqliteTempStore: SQLiteTempStore

    public let sqliteSynchronous: SQLiteSynchronous

    public init(
        estateID: UUID,
        backend: BackendConfiguration,
        encryptionConfig: EstateEncryptionConfig = .plaintext,
        cacheConfig: EstateCacheConfig = .disabled,
        novelTokenTagger: NovelTokenTaggerChoice = .hmm,
        residencyHint: ResidencyHint = .ramResident,
        sqliteCacheSize: Int? = nil,
        sqliteTempStore: SQLiteTempStore = .sqliteDefault,
        sqliteSynchronous: SQLiteSynchronous = .normal
    ) {
        self.estateID = estateID
        self.backend = backend
        self.encryptionConfig = encryptionConfig
        self.cacheConfig = cacheConfig
        self.novelTokenTagger = novelTokenTagger
        self.residencyHint = residencyHint
        self.sqliteCacheSize = sqliteCacheSize
        self.sqliteTempStore = sqliteTempStore
        self.sqliteSynchronous = sqliteSynchronous
    }
}
