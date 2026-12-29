use super::refusal_answer::RefusalAnswer;
use crate::{SchemaDeclaration, SqliteStorage, Storage};
use serde_json::{json, Value};

pub(crate) fn migrate_store(storage: &SqliteStorage, schema: &SchemaDeclaration) -> Result<Value, RefusalAnswer> {
    match storage.migrate(schema) {
        Ok(()) => Ok(json!({
            "kit_id": schema.kit_id,
            "version": storage.current_schema_version_for(&schema.kit_id)?,
        })),
        Err(error) => {
            Err(RefusalAnswer { version: Some(storage.current_schema_version_for(&schema.kit_id)?), error })
        }
    }
}
