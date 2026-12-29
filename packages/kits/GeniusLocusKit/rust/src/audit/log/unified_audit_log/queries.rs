// audit/log/unified_audit_log/queries.rs — counts and HLC-ordered entry
// queries over the log.

use substrate_types::hlc::HLC;

use super::super::{AuditTier, EntryUUID, UnifiedAuditEntry};
use super::UnifiedAuditLog;

impl UnifiedAuditLog {
    pub fn count(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn ordered_entries(&self) -> Vec<UnifiedAuditEntry> {
        let mut entries: Vec<_> = self.entries.values().cloned().collect();
        entries.sort_by(|a, b| a.ordering_key().cmp(&b.ordering_key()));
        entries
    }

    pub fn entries_for_tier(&self, tier: AuditTier) -> Vec<UnifiedAuditEntry> {
        let mut entries: Vec<_> = self
            .entries
            .values()
            .filter(|e| e.tier == tier)
            .cloned()
            .collect();
        entries.sort_by(|a, b| a.ordering_key().cmp(&b.ordering_key()));
        entries
    }

    pub fn entries_for_row(&self, row_id: EntryUUID, tier: AuditTier) -> Vec<UnifiedAuditEntry> {
        let mut entries: Vec<_> = self
            .entries
            .values()
            .filter(|e| e.row_id == row_id && e.tier == tier)
            .cloned()
            .collect();
        entries.sort_by(|a, b| a.ordering_key().cmp(&b.ordering_key()));
        entries
    }

    pub fn entries_since(&self, cutoff: HLC) -> Vec<UnifiedAuditEntry> {
        let mut entries: Vec<_> = self
            .entries
            .values()
            .filter(|e| e.hlc > cutoff)
            .cloned()
            .collect();
        entries.sort_by(|a, b| a.ordering_key().cmp(&b.ordering_key()));
        entries
    }

    pub fn entries_as_of(&self, cutoff: HLC) -> Vec<UnifiedAuditEntry> {
        let mut entries: Vec<_> = self
            .entries
            .values()
            .filter(|e| e.hlc <= cutoff)
            .cloned()
            .collect();
        entries.sort_by(|a, b| a.ordering_key().cmp(&b.ordering_key()));
        entries
    }
}
