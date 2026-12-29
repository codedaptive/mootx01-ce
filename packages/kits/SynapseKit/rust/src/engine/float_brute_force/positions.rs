//! `FloatBruteForceIndex`: tombstoning and counting the slots at one logical position.

use super::*;

impl FloatBruteForceIndex {
    /// Tombstone every live slot at the logical position `(item_id,
    /// vector_index, model_id)`, whatever its model version, and return how
    /// many were live.
    ///
    /// The `vectors` table keys a row by that position (plus generation), so an
    /// upsert replaces the row whatever model version it carried before. A
    /// store mirroring an upsert into this index calls this first: it drops
    /// every slot the table row replaced, and a return of 0 tells the store the
    /// write added a new position rather than replacing one. One linear pass
    /// over the keys, the same cost as `remove`.
    pub(crate) fn remove_position(&mut self, item_id: &str, vector_index: u32, model_id: &str) -> usize {
        let Some(arr) = self.array.as_mut() else { return 0 };
        let mut removed = 0;
        for i in 0..arr.keys.len() {
            let key = &arr.keys[i];
            if key.item_id != item_id || key.vector_index != vector_index || key.model_id != model_id
                || arr.is_tombstoned(i)
            {
                continue;
            }
            let word = i / 64;
            while arr.tombstones.len() <= word {
                arr.tombstones.push(0u64);
            }
            arr.tombstones[word] |= 1u64 << (i % 64);
            removed += 1;
        }
        removed
    }

    /// How many live (untombstoned) slots sit at the logical position
    /// `(item_id, vector_index, model_id)`, whatever their model version. The
    /// mirror keeps this at most 1. Test probe; one linear pass.
    #[cfg(test)]
    pub(crate) fn live_slot_count(&self, item_id: &str, vector_index: u32, model_id: &str) -> usize {
        let Some(arr) = self.array.as_ref() else { return 0 };
        (0..arr.keys.len())
            .filter(|&i| {
                let key = &arr.keys[i];
                key.item_id == item_id
                    && key.vector_index == vector_index
                    && key.model_id == model_id
                    && !arr.is_tombstoned(i)
            })
            .count()
    }
}
