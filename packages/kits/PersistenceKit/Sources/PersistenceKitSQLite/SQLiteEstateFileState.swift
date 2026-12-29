// SQLiteEstateFileState.swift
//
// The admission open's classification of an estate file (PERSISTENCEKIT_SPEC B-35).

/// The state of an existing estate file as the admission open found it.
public enum SQLiteEstateFileState: Sendable, Equatable, Hashable {
    /// Zero pages (`page_count` 0) under the admission's shared lock: a zero-length
    /// file with one link and a `-wal` absent or empty (EstateEncryption's Empty
    /// identity, with the `-journal` not consulted; see `admit(configuration:)`
    /// step 5). A new estate (R-38); `activate()` writes page 1.
    case empty
    /// A plaintext SQLite file (the 16-byte `"SQLite format 3\0"` magic), with the
    /// journal format its header records.
    case plaintext(journal: SQLiteJournalFormat)
    /// No plaintext magic: keyed with the configured full-database key, and page 1
    /// read through that key.
    case ciphertext
}
