use super::*;

/// The storage of `record`'s estate for the preference table step, `None`
/// when a SQLite estate has no database yet. A SQLite estate opens with the
/// plaintext configuration, which adopts the sibling install key when the
/// estate carries one (`SqliteStorage::new`), so an encrypted estate opens
/// encrypted; a PostgreSQL estate opens through its connection string and
/// declares the preferences table on the handle (creating it when absent),
/// so a later read decodes the TEXT key as text rather than as an integer.
pub(super) fn preference_storage(record: &EstateRecord) -> Result<Option<std::sync::Arc<dyn persistence_kit::Storage>>, StepCause> {
    use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
    match &record.backend {
        genius_locus_kit::EstateBackend::Sqlite => {
            let path = record.database_path();
            if !path.exists() {
                return Ok(None);
            }
            let storage = persistence_kit::sqlite::SqliteStorage::new(EstateConfiguration::new(
                uuid::Uuid::new_v4(),
                BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
            )).map_err(StepCause::owner_debug)?;
            Ok(Some(std::sync::Arc::new(storage)))
        }
        genius_locus_kit::EstateBackend::Postgresql { connection_string } => {
            let storage = persistence_kit::postgres::PostgresStorage::new(EstateConfiguration::new(
                uuid::Uuid::new_v4(),
                BackendConfiguration::Postgresql {
                    connection_string: connection_string.clone(),
                    pool_size: 1,
                    connection_timeout_secs: 10.0,
                    idle_timeout_secs: 60.0,
                },
            )).map_err(StepCause::owner_debug)?;
            let storage: std::sync::Arc<dyn persistence_kit::Storage> = std::sync::Arc::new(storage);
            // Declare the preferences table on this handle before any read: an undeclared handle decodes its TEXT key as i64.
            genius_locus_kit::estate_preference_table::EstatePreferenceTable::new(std::sync::Arc::clone(&storage))
                .ensure().map_err(StepCause::owner_debug)?;
            Ok(Some(storage))
        }
    }
}
