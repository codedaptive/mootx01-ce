//! `SubstringTable`: one band's substring-to-slots table.

use super::*;

// ── Internal types ───────────────────────────────────────────────────────────

/// One band's hash table: substring bit-value → sorted Vec of record slots.
///
/// Postings hold slots (see `MIHIndex::slot_keys`), so two distinct vectors
/// sharing an item_id but differing in vector_index or model_id stay separate
/// entries. The VectorStore schema UNIQUE constraint is
/// (item_id, vector_index, model_id, generation).
///
/// Slots in each posting list are kept sorted ascending (§1.2 invariant):
/// candidate enumeration is then deterministic regardless of HashMap
/// iteration order.
#[derive(Debug, Default, Clone)]
pub(super) struct SubstringTable {
    /// key = substring bit-value, value = record SLOTS sorted ascending. A
    /// slot is the index's own dense integer for a record
    /// (`MIHIndex::slot_keys`). Postings hold slots rather than the
    /// VectorRecordKey: hashing and comparing three strings per candidate
    /// (seen set, codes map, posting order) dominated search time on large
    /// estates. A slot is one integer compare and one array read.
    pub(super) map: HashMap<u64, Vec<u32>>,
}

impl SubstringTable {
    /// Insert `slot` into the posting list for `key`, maintaining sort order.
    pub(super) fn insert(&mut self, key: u64, slot: u32) {
        let list = self.map.entry(key).or_default();
        let pos = list.partition_point(|x| *x < slot);
        list.insert(pos, slot);
    }

    /// Remove `slot` from the posting list for `key`.
    /// Drops the entry if the list becomes empty.
    pub(super) fn remove(&mut self, key: u64, slot: u32) {
        if let Some(list) = self.map.get_mut(&key) {
            if let Ok(pos) = list.binary_search(&slot) {
                list.remove(pos);
            }
            if list.is_empty() {
                self.map.remove(&key);
            }
        }
    }
}
