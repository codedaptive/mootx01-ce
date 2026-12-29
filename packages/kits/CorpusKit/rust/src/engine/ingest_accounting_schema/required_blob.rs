use super::malformed;
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

pub(super) fn required_blob<'a>(row: &'a StorageRow, name: &str) -> CorpusKitResult<&'a [u8]> {
    match row.get(name) {
        Some(TypedValue::Blob(value)) => Ok(value),
        _ => Err(malformed(format!("invalid required blob column {name}"))),
    }
}
