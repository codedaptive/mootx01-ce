use super::malformed;
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

pub(super) fn required_timestamp(row: &StorageRow, name: &str) -> CorpusKitResult<i64> {
    match row.get(name) {
        Some(TypedValue::Timestamp(value)) => Ok(*value),
        Some(TypedValue::Text(value)) => persistence_kit::timestamp::parse_iso8601(value)
            .ok_or_else(|| malformed(format!("invalid ISO8601 column {name}"))),
        _ => Err(malformed(format!("invalid required timestamp column {name}"))),
    }
}
