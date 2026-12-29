use std::collections::HashMap;

use crate::keyed_commitment::KeyedCommitmentAuditEntry;
use super::CommitmentAuditLog;

impl CommitmentAuditLog {
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    /// Add a single entry. Idempotent: re-adding an entry with the
    /// same content hash is a no-op.
    pub fn add(&mut self, entry: KeyedCommitmentAuditEntry) {
        self.entries.entry(entry.id).or_insert(entry);
    }

    /// CRDT join. Merging two logs is set union of entries.
    pub fn merge(&mut self, other: &CommitmentAuditLog) {
        for (id, entry) in &other.entries {
            self.entries.entry(*id).or_insert_with(|| entry.clone());
        }
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }

    /// All entries in tombstone-HLC order.
    pub fn ordered_entries(&self) -> Vec<&KeyedCommitmentAuditEntry> {
        let mut v: Vec<&KeyedCommitmentAuditEntry> = self.entries.values().collect();
        v.sort_by_key(|a| a.tombstone_hlc);
        v
    }

    /// Entries for a specific drawer.
    pub fn entries_for_drawer(&self, drawer_id: &[u8; 16]) -> Vec<&KeyedCommitmentAuditEntry> {
        let mut v: Vec<&KeyedCommitmentAuditEntry> = self.entries.values()
            .filter(|e| &e.drawer_id == drawer_id)
            .collect();
        v.sort_by_key(|a| a.tombstone_hlc);
        v
    }
}
