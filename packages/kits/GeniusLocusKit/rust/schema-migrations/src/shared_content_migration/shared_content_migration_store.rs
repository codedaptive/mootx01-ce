// The store that loads and saves the singleton migration record.

use persistence_kit::{Column, ColumnDeclaration, SchemaDeclaration, Storage, StoragePredicate, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

use super::{SharedContentMigrationError, SharedContentMigrationRecord, SharedContentMigrationState};

const SINGLETON_ID: &str = "shared-content-1.1";

pub struct SharedContentMigrationStore {
    storage: Arc<dyn Storage>,
}

impl SharedContentMigrationStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "GLKSharedContentMigration",
            1,
            vec![TableDeclaration::new(
                "glk_shared_content_migration",
                vec![
                    ColumnDeclaration::text("id"),
                    ColumnDeclaration::text("state"),
                    ColumnDeclaration::json("record"),
                    ColumnDeclaration::timestamp("updated_at"),
                ],
                vec!["id".to_string()],
            )],
        )
    }

    pub fn new(storage: Arc<dyn Storage>) -> Self {
        SharedContentMigrationStore { storage }
    }

    pub fn load(
        &self,
    ) -> Result<Option<SharedContentMigrationRecord>, SharedContentMigrationError> {
        let rows = self
            .storage
            .row_store()
            .query(
                "glk_shared_content_migration",
                Some(&StoragePredicate::Eq(
                    Column::new("glk_shared_content_migration", "id"),
                    TypedValue::Text(SINGLETON_ID.to_string()),
                )),
                &[],
                Some(1),
                None,
            )
            .map_err(|e| SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::Discovered,
                reason: e.to_string(),
            })?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        // Primitive tolerance: JSON columns may come back as Json, Blob, or Text.
        let data: Vec<u8> = match row.get("record") {
            Some(TypedValue::Json(d)) => d.clone(),
            Some(TypedValue::Blob(d)) => d.clone(),
            Some(TypedValue::Text(t)) => t.clone().into_bytes(),
            _ => {
                return Err(SharedContentMigrationError::StorageFailure {
                    state: SharedContentMigrationState::Discovered,
                    reason: "migration record payload is missing or malformed".to_string(),
                })
            }
        };
        serde_json::from_slice(&data).map(Some).map_err(|e| {
            SharedContentMigrationError::StorageFailure {
                state: SharedContentMigrationState::Discovered,
                reason: format!("record decode: {e}"),
            }
        })
    }

    pub fn save(
        &self,
        record: &SharedContentMigrationRecord,
        now_millis: i64,
    ) -> Result<(), SharedContentMigrationError> {
        let bytes = serde_json::to_vec(record).map_err(|e| {
            SharedContentMigrationError::StorageFailure {
                state: record.state,
                reason: format!("record encode: {e}"),
            }
        })?;
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("id".into(), TypedValue::Text(SINGLETON_ID.to_string()));
        values.insert(
            "state".into(),
            TypedValue::Text(format!("{:?}", record.state)),
        );
        values.insert("record".into(), TypedValue::Json(bytes));
        values.insert("updated_at".into(), TypedValue::Timestamp(now_millis));
        self.storage
            .row_store()
            .upsert("glk_shared_content_migration", values, &["id".to_string()])
            .map_err(|e| SharedContentMigrationError::StorageFailure {
                state: record.state,
                reason: e.to_string(),
            })?;
        Ok(())
    }
}
