use super::encode_statement_outcome::encode_statement_outcome;
use crate::sqlite::BoundStatement;
use crate::{SqliteStorage, StorageResult};
use serde_json::{json, Value};

pub(crate) fn transact_store(storage: &SqliteStorage, statements: &[BoundStatement]) -> StorageResult<Value> {
    let outcomes = storage.run_bound_statements(statements)?;
    Ok(json!({ "statements": outcomes.iter().map(encode_statement_outcome).collect::<Vec<_>>() }))
}
