use std::collections::HashMap;

use crate::hlc::HLC;
use crate::row::RowId;

use super::{AuditEntry, GSetAuditLog, GSetError};

impl GSetAuditLog {
    /// Empty log.
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    /// Builds a log from entries in order. A later entry with the same id
    /// replaces an earlier one; construction is infallible. This is the
    /// known divergence BUG K-515 (R-164 item 2): unlike `add` and `merge`,
    /// which return `IdCollision` for same-id entries with different content,
    /// the constructor keeps the last entry. The signature is held pending a
    /// coordination decision (SPEC § 7).
    pub fn from_entries(entries: Vec<AuditEntry>) -> Self {
        let mut log = Self::new();
        for entry in entries {
            log.entries.insert(entry.id, entry);
        }
        log
    }

    /// Adds an entry; an identical entry is a no-op. Returns `IdCollision`
    /// without changing the log if the id already has different content.
    ///
    /// SECURITY NOTE: Compares content for known ids; does not recompute
    /// SHA-256. Peer ingress must verify writer-supplied content hashes.
    pub fn add(&mut self, entry: AuditEntry) -> Result<(), GSetError> {
        if let Some(existing) = self.entries.get(&entry.id) {
            return if existing == &entry {
                Ok(())
            } else {
                Err(GSetError::IdCollision { id: entry.id })
            };
        }
        self.entries.insert(entry.id, entry);
        Ok(())
    }

    /// CRDT set union: commutative, associative and idempotent for
    /// nonconflicting entries. Returns `IdCollision` atomically on a conflict.
    ///
    /// SECURITY NOTE: Checks every known-id collision before any insertion;
    /// peer ingress remains responsible for content-hash verification.
    pub fn merge(&mut self, other: &GSetAuditLog) -> Result<(), GSetError> {
        // Validate first for atomicity; the smallest conflicting id makes the
        // error deterministic when more than one incoming entry conflicts.
        let collision = other.entries.iter().filter_map(|(id, entry)| {
            self.entries.get(id).filter(|existing| *existing != entry).map(|_| *id)
        }).min();
        if let Some(id) = collision {
            return Err(GSetError::IdCollision { id });
        }
        for (id, entry) in &other.entries {
            self.entries.entry(*id).or_insert_with(|| entry.clone());
        }
        Ok(())
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the log holds no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// All entries in ascending (HLC, byte-lex id) order. Projection
    /// (cookbook § 5.3) applies these to a fresh state to compute the visible estate.
    pub fn ordered_entries(&self) -> Vec<AuditEntry> {
        let mut v: Vec<AuditEntry> = self.entries.values().cloned().collect();
        v.sort_by(|a, b| a.hlc.cmp(&b.hlc).then_with(|| a.id.cmp(&b.id)));
        v
    }

    /// Entries scoped to a single row, in ascending (HLC, byte-lex id) order.
    /// Drives the row-state automaton (cookbook § 9).
    pub fn entries_for_row(&self, row_id: RowId) -> Vec<AuditEntry> {
        let mut v: Vec<AuditEntry> = self.entries.values()
            .filter(|e| e.row_id == row_id)
            .cloned()
            .collect();
        v.sort_by(|a, b| a.hlc.cmp(&b.hlc).then_with(|| a.id.cmp(&b.id)));
        v
    }

    /// Entries strictly after a given HLC, in ascending (HLC, byte-lex id)
    /// order. Used by the sync protocol to ship the delta to a peer.
    pub fn entries_since(&self, cutoff: &HLC) -> Vec<AuditEntry> {
        let mut v: Vec<AuditEntry> = self.entries.values()
            .filter(|e| e.hlc > *cutoff)
            .cloned()
            .collect();
        v.sort_by(|a, b| a.hlc.cmp(&b.hlc).then_with(|| a.id.cmp(&b.id)));
        v
    }
}
