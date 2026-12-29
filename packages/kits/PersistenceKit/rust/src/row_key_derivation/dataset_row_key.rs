//! dataset_row_key: a dataset row's notification identity.

use std::collections::BTreeMap;
use uuid::Uuid;
use super::parse_uuid_text;
use crate::{RowKey, TypedValue};

/// Dataset notification identity: row_id UUID or hyphenated UUID text, else a fresh key.
pub(crate) fn dataset_row_key(row: &BTreeMap<String, TypedValue>) -> RowKey {
    match row.get("row_id") {
        Some(TypedValue::Uuid(key)) => *key,
        Some(TypedValue::Text(text)) => parse_uuid_text(text).unwrap_or_else(Uuid::new_v4),
        _ => Uuid::new_v4(),
    }
}
