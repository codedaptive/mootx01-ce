use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use persistence_kit::TypedValue;
use crate::types::SyncResult;
use super::sync_value_box::SyncValueBox;

/// Codable wrapper for a row's values map.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncValueMap {
    pub entries: BTreeMap<String, SyncValueBox>,
}

impl SyncValueMap {
    /// Box a row for the wire, dividing timestamp milliseconds by 1000
    /// toward zero, including timestamps nested in arrays.
    pub fn from_typed(raw: BTreeMap<String, TypedValue>) -> Self {
        let entries = raw.into_iter().map(|(k, v)| (k, SyncValueBox::from(v))).collect();
        SyncValueMap { entries }
    }

    /// Convert a row to storage values, refusing the entire map if any
    /// timestamp (including an array element) is outside the wire range.
    pub fn into_typed(self) -> SyncResult<BTreeMap<String, TypedValue>> {
        self.entries
            .into_iter()
            .map(|(k, v)| TypedValue::try_from(v).map(|value| (k, value)))
            .collect()
    }
}
