//! TableChange: one row change notification.

use super::{ChangeOrigin, StorageEvent};
use crate::types::{RowKey, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

#[derive(Debug, Clone)]
pub struct TableChange {
    pub table: String,
    pub event: StorageEvent,
    pub row_key: Option<RowKey>,
    pub values: Option<BTreeMap<String, TypedValue>>,
    pub hlc: Option<HLC>,
    /// Origin of this change (local write vs. inbound sync application).
    /// Defaults to `ChangeOrigin::Local`. Set to `ChangeOrigin::SyncApply`
    /// for writes from `apply_inbound` so the outbound observer can discard
    /// them (echo suppression, I-10).
    pub origin: ChangeOrigin,
    /// The set of column names that actually changed in this write.
    ///
    /// - `None` (default): unknown — treat as "all columns potentially changed."
    ///   Backends that do not read the pre-write row stamp `None`.
    /// - `Some(set)`: exact set of columns whose stored value differed between
    ///   the pre-write and post-write row. For inserts this is all columns in
    ///   the stored row. For deletes this is always `None`.
    pub changed_columns: Option<std::collections::HashSet<String>>,
}
