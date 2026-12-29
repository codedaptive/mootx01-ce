use super::EncryptMigrationOutcome;

pub(super) fn encrypt_migration_in_order<Key, T>(
    clear: impl FnOnce() -> Result<(), String>,
    provide_key: impl FnOnce() -> Result<Key, String>,
    migrate: impl FnOnce(Key) -> Result<T, String>,
    record: impl FnOnce() -> Result<(), String>,
) -> EncryptMigrationOutcome<T> {
    use EncryptMigrationOutcome::*;

    if let Err(e) = clear() {
        return ClearFailed(e);
    }
    let key = match provide_key() {
        Ok(key) => key,
        Err(e) => return KeyFailed(e),
    };
    let migrated = match migrate(key) {
        Ok(result) => result,
        Err(e) => return MigrateFailed(e),
    };
    match record() {
        Ok(()) => Recorded(migrated),
        Err(e) => RecordFailed(migrated, e),
    }
}
