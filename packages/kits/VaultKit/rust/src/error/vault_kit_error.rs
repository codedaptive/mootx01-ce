//! `VaultKitError`, the error enum.

/// Errors produced by the VaultKit Rust port.
#[derive(Debug)]
pub enum VaultKitError {
    /// A filesystem operation failed (read, write, enumerate).
    Io(std::io::Error),

    /// The vault adapter rejected the vault or a note within it.
    AdapterError(String),

    /// The export target already has an entry of any kind: a file, a
    /// directory, or a symbolic link (live or broken, never followed). Nothing
    /// was written there and nothing was replaced. Carries the target path's
    /// display string.
    ExportTargetExists(String),

    /// SQLite initialization was refused in this process (R-272). Carries the
    /// original `StorageError`, preserving its rc. Raised by the palace read
    /// opens: PalaceBridge chroma/KG and MemPalaceChromaAdapter's read-only open.
    /// Never a missing-file or ordinary open failure; nothing was opened or written.
    SqliteInitializeRefused(persistence_kit::StorageError),

    /// The JSON seed file handed to `JsonImportBridge::import_seed` failed to
    /// decode or validate: malformed JSON, a wrong `format_version`, a record
    /// missing `event_time`, an unknown key, and every other rule
    /// `JsonSeedFile::parse` enforces. The message names the first offending
    /// element. This is the CALLER's file to fix, so ARIA answers it as an
    /// `invalid_argument` refusal carrying the message. `AdapterError` keeps
    /// the other import failures — a path that does not resolve, the on-disk
    /// byte ceiling, a lineage collision against the estate — which stay an
    /// availability refusal so paths and estate contents cannot be oracled.
    SeedFileInvalid(String),

    /// A note was skipped because it would violate invariant I-5
    /// (empty content, empty room, empty addedBy, etc.).
    I5Violation(String),

    VerbError(String),

    StorageFailure { verb: String, class: persistence_kit::StorageErrorClass, reason: String },

    /// A `CorpusDocument` payload declared a `formatVersion` this build
    /// does not understand. Decoding is strict by design: an unknown
    /// version fails loudly with the offending value rather than
    /// best-effort parsing a shape this code has never seen.
    UnsupportedFormatVersion(i64),

    /// Canonical corpus JSON could not be encoded or decoded (malformed
    /// JSON, shape mismatch).
    Serialization(String),

    /// Export aborted because the estate's corpus appears bricked: recall
    /// returned 0 drawers but raw storage contains at least one drawer row.
    /// The most common cause is a poison timestamp in a drawer row that the
    /// scan-resilience path skips but `COUNT(*)` still sees. An empty export
    /// would be a silent data loss; we fail loud so the caller can investigate
    /// and repair before exporting.
    ExportBrickedEstate {
        /// Raw row count from `COUNT(*)` on the drawers table.
        drawer_count: usize,
        /// Human-readable explanation of why the export was aborted.
        reason: String,
    },
}
