use super::sync_error::SyncError;
use persistence_kit::StorageError;

impl SyncError {
    pub(crate) fn schema_refusal(error: &StorageError, context: &str) -> Option<SyncError> {
        let detail = format!("{}: {}", context, error);
        match error {
            StorageError::FrozenSchemaRequiresMigration { .. }
            | StorageError::StorageLayoutRequiresMigration { .. } => {
                Some(SyncError::SchemaUpgradeRequired { detail })
            }
            StorageError::SchemaMismatch { .. } => Some(SyncError::SchemaNewerThanBuild { detail }),
            _ => None,
        }
    }
}
