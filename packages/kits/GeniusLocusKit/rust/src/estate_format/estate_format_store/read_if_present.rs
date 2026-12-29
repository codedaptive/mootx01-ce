use persistence_kit::{Column, SchemaDeclaration, Storage, StorageError, StoragePredicate, StorageResult, TypedValue};

use crate::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};

impl EstateFormatStore {
    pub fn read_if_present(&self) -> Result<Option<EstateFormatVersion>, EstateFormatError> {
        Self::read_if_present_on(self.storage.as_ref())
    }

    pub fn read_if_present_on(
        storage: &dyn Storage,
    ) -> Result<Option<EstateFormatVersion>, EstateFormatError> {
        Self::read_with_attach(storage, |schema| storage.open_existing(schema))
    }

    pub(crate) fn read_with_attach(
        storage: &dyn Storage,
        attach: impl FnOnce(&SchemaDeclaration) -> StorageResult<()>,
    ) -> Result<Option<EstateFormatVersion>, EstateFormatError> {
        let registered = storage
            .current_schema_version_for("GLKEstateFormat")
            .map_err(|error| EstateFormatError::Storage(error.to_string()))?;
        match attach(&Self::declaration_at_ledger(registered)) {
            Ok(()) => {}
            Err(_) if registered == 0 => return Ok(None),
            Err(StorageError::StorageLayoutRequiresMigration {
                stored_version,
                current_version,
            }) => {
                return Err(EstateFormatError::MigrationRequired {
                    current: EstateFormatVersion::CURRENT,
                    cause: MigrationRequiredCause::StorageLayout {
                        stored: stored_version,
                        required: current_version,
                    },
                });
            }
            Err(error) => return Err(EstateFormatError::Storage(error.to_string())),
        }
        let rows = match storage.row_store().query(
            "glk_estate_format",
            Some(&StoragePredicate::Eq(
                Column::new("glk_estate_format", "id"),
                TypedValue::Text(Self::SINGLETON_ID.to_string()),
            )),
            &[],
            Some(1),
            None,
        ) {
            Ok(rows) => rows,
            Err(_) if registered == 0 => return Ok(None),
            Err(error) => return Err(EstateFormatError::Storage(error.to_string())),
        };
        let Some(row) = rows.first() else {
            if registered == 0 {
                return Ok(None);
            }
            return Err(EstateFormatError::Storage(
                "registered singleton row is missing".to_string(),
            ));
        };
        let major = match row.get("major") {
            Some(TypedValue::Int(value)) => *value,
            _ => {
                return Err(EstateFormatError::Storage(
                    "registered singleton major is malformed".to_string(),
                ))
            }
        };
        let minor = match row.get("minor") {
            Some(TypedValue::Int(value)) => *value,
            _ => {
                return Err(EstateFormatError::Storage(
                    "registered singleton minor is malformed".to_string(),
                ))
            }
        };
        Ok(Some(EstateFormatVersion {
            major: u32::try_from(major).map_err(|_| {
                EstateFormatError::Storage("estate-format major out of range".to_string())
            })?,
            minor: u32::try_from(minor).map_err(|_| {
                EstateFormatError::Storage("estate-format minor out of range".to_string())
            })?,
        }))
    }
}
