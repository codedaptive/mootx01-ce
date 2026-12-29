#[derive(Debug, PartialEq, Eq)]
pub(super) enum EncryptMigrationOutcome<T> {
    ClearFailed(String),
    KeyFailed(String),
    MigrateFailed(String),
    Recorded(T),
    RecordFailed(T, String),
}
