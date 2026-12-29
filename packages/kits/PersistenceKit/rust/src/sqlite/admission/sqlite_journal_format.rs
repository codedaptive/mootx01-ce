/// The journal format of a plaintext estate file, from header bytes 18-19.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SqliteJournalFormat {
    /// Bytes 18-19 are `01 01`: a rollback-journal file.
    Rollback,
    /// Bytes 18-19 are `02 02`: a write-ahead-log file.
    Wal,
}
