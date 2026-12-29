use super::malformed;
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

pub(super) fn required_text<'a>(row: &'a StorageRow, name: &str) -> CorpusKitResult<&'a str> {
    match row.get(name) {
        Some(TypedValue::Text(value)) => Ok(value),
        _ => Err(malformed(format!("invalid required text column {name}"))),
    }
}
