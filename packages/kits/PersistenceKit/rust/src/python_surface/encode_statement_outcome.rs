use super::hex_blob::HexBlob;
use crate::sqlite::StatementOutcome;
use rusqlite::types::Value as SqlValue;
use serde_json::{json, Map, Value};

pub(crate) fn encode_statement_outcome(outcome: &StatementOutcome) -> Value {
    match outcome {
        StatementOutcome::Changes(changes) => json!({ "changes": changes }),
        StatementOutcome::Rows(rows) => {
            let rows: Vec<Value> = rows
                .iter()
                .map(|cells| {
                    Value::Object(cells.iter().map(|(name, cell)| (name.clone(), encode_cell(cell))).collect::<Map<_, _>>())
                })
                .collect();
            json!({ "rows": rows })
        }
    }
}

fn encode_cell(cell: &SqlValue) -> Value {
    match cell {
        SqlValue::Null => Value::Null,
        SqlValue::Integer(integer) => json!(integer),
        SqlValue::Real(real) => json!(real),
        SqlValue::Text(text) => json!(text),
        SqlValue::Blob(bytes) => json!({ "blob": HexBlob::encode(bytes) }),
    }
}
