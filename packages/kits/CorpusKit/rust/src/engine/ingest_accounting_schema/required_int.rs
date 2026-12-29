use super::malformed;
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

pub(super) fn required_int(row: &StorageRow, name: &str) -> CorpusKitResult<i64> {
    match row.get(name) {
        Some(TypedValue::Int(value)) => Ok(*value),
        _ => Err(malformed(format!("invalid required integer column {name}"))),
    }
}
