// audit/projection/unified_projection_key.rs — the tier-scoped row key of a
// projection.

use super::super::log::{AuditTier, EntryUUID};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct UnifiedProjectionKey {
    pub tier: AuditTier,
    pub row_id: EntryUUID,
}
