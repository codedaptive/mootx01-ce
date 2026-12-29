// audit/projection/unified_projection.rs — the projected state of every row,
// keyed by tier and row id.

use std::collections::BTreeMap;

use super::super::log::{AuditTier, EntryUUID};
use super::{UnifiedProjectionKey, UnifiedRowProjection};

#[derive(Clone, Debug, Eq, PartialEq, Default)]
pub struct UnifiedProjection {
    pub rows: BTreeMap<UnifiedProjectionKey, UnifiedRowProjection>,
}

impl UnifiedProjection {
    pub fn count(&self) -> usize {
        self.rows.len()
    }
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn row(&self, tier: AuditTier, row_id: EntryUUID) -> Option<&UnifiedRowProjection> {
        self.rows.get(&UnifiedProjectionKey { tier, row_id })
    }

    pub fn rows_in_tier(&self, tier: AuditTier) -> Vec<&UnifiedRowProjection> {
        self.rows.values().filter(|r| r.tier == tier).collect()
    }
}
