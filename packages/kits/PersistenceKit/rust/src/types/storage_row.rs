//! `StorageRow`: one row, keyed by column name.

use super::TypedValue;
use std::collections::BTreeMap;

/// One row, keyed by column name.
#[derive(Debug, Clone, Default)]
pub struct StorageRow {
    pub values: BTreeMap<String, TypedValue>,
}

impl StorageRow {
    pub fn new(values: BTreeMap<String, TypedValue>) -> Self {
        StorageRow { values }
    }

    pub fn from_pairs(pairs: impl IntoIterator<Item = (impl Into<String>, TypedValue)>) -> Self {
        StorageRow {
            values: pairs.into_iter().map(|(k, v)| (k.into(), v)).collect(),
        }
    }

    pub fn get(&self, column: &str) -> Option<&TypedValue> {
        self.values.get(column)
    }
}
