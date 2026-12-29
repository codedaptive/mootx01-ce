use super::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};
use persistence_kit::StorageError;

/// The Display text of a failed estate open. A component whose ledger row is missing or older reads as
/// `EstateFormatError::MigrationRequired`; any other storage error keeps its own text.
pub(crate) fn open_refusal_text(error: &StorageError) -> String {
    match error {
        StorageError::FrozenSchemaRequiresMigration { kit_id, stored_version, declared_version } => {
            EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::KitSchema {
                    kit: kit_id.clone(),
                    stored: *stored_version,
                    required: *declared_version,
                },
            }
            .to_string()
        }
        other => other.to_string(),
    }
}
