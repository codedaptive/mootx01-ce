// estate_format_store.rs: the estate-format singleton store: its schema, stamp and current-format check.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, Storage, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

use super::{EstateFormatError, EstateFormatVersion, MigrationRequiredCause};

mod read_if_present;

pub struct EstateFormatStore {
    storage: Arc<dyn Storage>,
}

impl EstateFormatStore {
    const SINGLETON_ID: &'static str = "estate-format";

    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "GLKEstateFormat",
            1,
            vec![TableDeclaration::new(
                "glk_estate_format",
                vec![
                    ColumnDeclaration::text("id"),
                    ColumnDeclaration::int("major"),
                    ColumnDeclaration::int("minor"),
                    ColumnDeclaration::timestamp("updated_at"),
                ],
                vec!["id".to_string()],
            )],
        )
    }

    pub fn new(storage: Arc<dyn Storage>) -> Self {
        Self { storage }
    }

    /// The format table's declaration at the version the GLKEstateFormat ledger
    /// records. The read registers it with `open_existing` before the query, so
    /// the stamp read is declared on this storage instance (S-205 item 5, S-221
    /// R3). At ledger 0 the declaration carries version 0, which is what lets
    /// `open_existing`'s ledger gate pass on a table the composite created
    /// without recording this kit; the table itself is still validated column by
    /// column. The layout is version 1's, the only one this kit has declared.
    fn declaration_at_ledger(ledger: i32) -> SchemaDeclaration {
        let mut declaration = Self::schema_declaration();
        declaration.version = ledger;
        declaration
    }

    pub fn stamp(
        &self,
        version: EstateFormatVersion,
        now_millis: i64,
    ) -> Result<(), EstateFormatError> {
        self.storage
            .open(&Self::schema_declaration())
            .map_err(|error| EstateFormatError::Storage(error.to_string()))?;
        let mut values = BTreeMap::new();
        values.insert(
            "id".to_string(),
            TypedValue::Text(Self::SINGLETON_ID.to_string()),
        );
        values.insert("major".to_string(), TypedValue::Int(version.major as i64));
        values.insert("minor".to_string(), TypedValue::Int(version.minor as i64));
        values.insert("updated_at".to_string(), TypedValue::Timestamp(now_millis));
        self.storage
            .row_store()
            .upsert("glk_estate_format", values, &["id".to_string()])
            .map_err(|error| EstateFormatError::Storage(error.to_string()))?;
        Ok(())
    }

    pub fn require_current(&self) -> Result<(), EstateFormatError> {
        Self::require_current_on(self.storage.as_ref())
    }

    pub fn require_current_on(storage: &dyn Storage) -> Result<(), EstateFormatError> {
        let Some(found) = Self::read_if_present_on(storage)? else {
            return Err(EstateFormatError::MigrationRequired {
                current: EstateFormatVersion::CURRENT,
                cause: MigrationRequiredCause::Unstamped,
            });
        };
        let current = EstateFormatVersion::CURRENT;
        if found < current {
            return Err(EstateFormatError::MigrationRequired {
                current,
                cause: MigrationRequiredCause::FormatStamp { stored: found, required: current },
            });
        }
        if found > current {
            return Err(EstateFormatError::Unsupported {
                found,
                current: EstateFormatVersion::CURRENT,
            });
        }
        Ok(())
    }
}
