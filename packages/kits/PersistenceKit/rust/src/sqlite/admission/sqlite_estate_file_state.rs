use super::SqliteJournalFormat;

/// The state of an existing estate file as the admission open found it,
/// classified from the admission's own connection under a shared lock.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SqliteEstateFileState {
    /// A zero-length file with no pages: for the key decision, a regular file
    /// of length zero with one link whose `-wal` is absent or empty, and under
    /// the shared lock `page_count` 0. Unlike EstateEncryption's `Empty`
    /// identity, a `-journal` beside it is not consulted
    /// (`file_state_through` says why).
    Empty,
    /// A plaintext SQLite database (the "SQLite format 3\0" magic), in the
    /// journal format its header bytes 18-19 select.
    Plaintext {
        /// The journal format the file is in.
        journal: SqliteJournalFormat,
    },
    /// No plaintext magic: a SQLCipher database whose page 1 decoded with the
    /// key the admission chose.
    Ciphertext,
}
