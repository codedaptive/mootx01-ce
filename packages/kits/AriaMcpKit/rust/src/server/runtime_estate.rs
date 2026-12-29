/// The estate a server runtime opens, decided by the caller from the estate
/// catalog and passed in. Nothing in this kit reads an estate path or a
/// connection string from the environment.
#[derive(Debug, Clone)]
pub enum RuntimeEstate {
    /// A SQLite estate: the record's `estate.sqlite`, opened as the record
    /// decides (`EstateOpening::for_record`). The caller resolves `encryption_config`, and the requested
    /// at-rest posture is `EstateManifestEncryption::for_config(&encryption_config)`,
    /// which the posture check and the manifest refresh both read. An
    /// `Off` request opens under PersistenceKit's `Off` mode, which refuses a
    /// non-plaintext file. The stamp check before it (`admit_existing_sqlite_estate`)
    /// takes no config and reads an encrypted file's `db.key` read-only. The open first
    /// checks the file and key (`require_config_posture`), then creates the
    /// directory and checks the stamp. An `Encrypted` request on a
    /// plaintext file with no key beside it is refused there. The posture check never
    /// refuses an `Off` request, which needs no key. A plaintext file with a key beside it is R-32's
    /// encryption-pending state under a `Plaintext` or `Encrypted` request, and opens
    /// under either (S-208). The manifest refresh checks the posture again against the
    /// opened file before it writes, and in the pending state writes nothing. Under the
    /// frozen posture the manifest is not refreshed (the recheck still runs) and no
    /// directory is created.
    Sqlite {
        record: genius_locus_kit::EstateRecord,
        opening: crate::estate_registry::EstateOpening,
        /// The encryption config the caller resolved, as GeniusLocusKit's
        /// `EstateOpenPosture::resolve` returns it.
        encryption_config: persistence_kit::EstateEncryptionConfig,
    },
    /// A PostgreSQL estate at the record's connection string, opened as the
    /// record decides.
    Postgresql {
        connection_string: String,
        opening: crate::estate_registry::EstateOpening,
    },
    /// The in-memory backend (`--in-memory`): the estate lives and dies with
    /// the process. The caller still resolves its catalog record first, so a
    /// bad `--db` is refused before the backend is chosen; the opening it
    /// passes is always `EstateOpening::TRANSIENT`.
    InMemory { opening: crate::estate_registry::EstateOpening },
}
