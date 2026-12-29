// audit/projection/unified_row_projection.rs — one row's folded state: its
// fields, last HLC and verb, and tombstone flags.

use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

use super::super::log::{AuditTier, EntryUUID, UnifiedAuditValue, UnifiedAuditVerb};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnifiedRowProjection {
    pub tier: AuditTier,
    pub row_id: EntryUUID,
    pub fields: BTreeMap<String, UnifiedAuditValue>,
    pub last_hlc: HLC,
    pub last_verb: UnifiedAuditVerb,
    pub withdrawn: bool,
    pub expunged: bool,
}

impl UnifiedRowProjection {
    pub(super) fn fresh(tier: AuditTier, row_id: EntryUUID) -> Self {
        Self {
            tier,
            row_id,
            fields: BTreeMap::new(),
            last_hlc: HLC::ZERO,
            last_verb: UnifiedAuditVerb::Capture,
            withdrawn: false,
            expunged: false,
        }
    }
}
