use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use super::packed_hlc::PackedHLC;

/// Per-column HLC map for the `fieldLevelLWW` conflict policy (B-8).
///
/// Stores one `PackedHLC` per column name. Wire format:
/// `{"entries": {"col": {"physicalTime":…,"logicalCount":…,"nodeID":…}}}`.
///
/// WHY `BTreeMap` (not `HashMap`):
/// `BTreeMap` serialises keys in alphabetical order, producing deterministic
/// JSON output regardless of insertion order. Byte-level parity is required by C-8.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ColumnHLCMap {
    pub entries: BTreeMap<String, PackedHLC>,
}

impl ColumnHLCMap {
    pub fn new() -> Self {
        ColumnHLCMap {
            entries: BTreeMap::new(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Merge two ColumnHLCMaps, keeping the highest HLC per column.
    /// Commutative: `a.merge(&b)` and `b.merge(&a)` produce the same result.
    pub fn merge(&self, other: &ColumnHLCMap) -> ColumnHLCMap {
        let mut result = self.entries.clone();
        for (column, other_hlc) in &other.entries {
            let entry = result.entry(column.clone()).or_insert(*other_hlc);
            // Keep the higher HLC: compare physical_time, then logical_count, then node_id.
            let packed_other = other_hlc;
            if packed_other.physical_time > entry.physical_time
                || (packed_other.physical_time == entry.physical_time
                    && packed_other.logical_count > entry.logical_count)
                || (packed_other.physical_time == entry.physical_time
                    && packed_other.logical_count == entry.logical_count
                    && packed_other.node_id > entry.node_id)
            {
                *entry = *other_hlc;
            }
        }
        ColumnHLCMap { entries: result }
    }
}
