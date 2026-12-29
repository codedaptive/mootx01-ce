use super::*;

pub fn refuse_non_persistence_kit_store(
    conn: &Connection,
    config: &EstateConfiguration,
) -> StorageResult<bool> {
    if has_no_tables(conn)? {
        return Ok(false);
    }
    if main_base_table_exists(conn, "_storagekit_migrations")? || main_base_table_exists(conn, "_storagekit_audit")? {
        return Ok(true);
    }
    let BackendConfiguration::Sqlite { path, .. } = &config.backend else {
        return Err(StorageError::InvalidConfiguration { reason: "expected a SQLite configuration".into() });
    };
    Err(StorageError::NotAPersistenceKitStore { location: path.clone() })
}
