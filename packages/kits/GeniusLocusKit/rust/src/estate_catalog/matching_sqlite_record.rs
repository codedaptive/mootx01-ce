// EstateCatalog::matching_sqlite_record: the registered SQLite record a caller's record names.

use super::EstateBackend;
use super::EstateCatalog;
use super::EstateCatalogError;
use super::EstateRecord;
use super::EstateRecordKind;
use super::lexical_directory_key::lexical_directory_key;

impl EstateCatalog {
    /// The registered SQLite record that `expected` names, matched on name,
    /// kind, directory and full backend. Reads no file.
    pub(super) fn matching_sqlite_record(&self, expected: &EstateRecord) -> Result<&EstateRecord, EstateCatalogError> {
        let record = self
            .registered_position(&expected.name)
            .map(|i| &self.records[i])
            .ok_or_else(|| EstateCatalogError::UnknownName(expected.name.clone()))?;
        // Public record fields can bypass constructor normalisation. Compare
        // both directories by `lexical_directory_key`, where a `..` at the root
        // clamps to the root, without filesystem alias resolution.
        if expected.kind != EstateRecordKind::Registered
            || lexical_directory_key(&expected.directory) != lexical_directory_key(&record.directory)
            || expected.backend != record.backend
        {
            return Err(EstateCatalogError::RecordMismatch {
                name: expected.name.clone(),
                expected_directory: expected.directory.clone(),
                actual_directory: record.directory.clone(),
            });
        }
        // A PostgreSQL estate keeps its data behind a connection string, so no
        // file in its directory shows whether it holds any.
        if record.backend != EstateBackend::Sqlite {
            return Err(EstateCatalogError::NotSqliteEstate(record.name.clone()));
        }
        Ok(record)
    }
}
