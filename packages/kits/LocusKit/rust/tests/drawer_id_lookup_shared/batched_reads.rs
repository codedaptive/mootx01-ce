// codechi:test zut
//! Batched reads expand each id to its spellings before chunking.

use std::collections::BTreeSet;

use super::support::{each_backend, lookup, plant, tid, drawer_ids};

fn as_strs(items: &[String]) -> Vec<&str> {
    items.iter().map(String::as_str).collect()
}

fn distinct(items: &[String]) -> usize {
    items.iter().collect::<BTreeSet<_>>().len()
}

// MARK: - 3. Batched reads

/// A frontier of 460 ids, half stored in each spelling, is found in full. Its 920 spellings
/// cross the 900-value statement bound, so the expansion must happen before the chunking.
// slow: crossing the 900-value bound needs over 450 ids in two spellings; each is
// planted by its own `add_drawer` source transaction on both backends, and every
// in-memory transaction clones the whole storage state (`InMemoryStorage::transaction`).
// Measured alone (2026-11-05): about 6 s of CPU; 46.6 s wall at machine load 63.
#[test]
fn batched_reads_expand_before_chunking() {
    each_backend("batched_reads_expand_before_chunking", |backend| {
        let h = lookup(backend);
        let ids: Vec<String> = (0..460).map(|i| tid(&format!("frontier-{i}"))).collect();
        for (index, id) in ids.iter().enumerate() {
            // Even indexes are planted uppercase, odd ones as Rust writes them.
            let planted = if index % 2 == 0 { id.to_uppercase() } else { id.clone() };
            plant(&h, &planted);
        }
        let upper: Vec<String> = ids.iter().map(|id| id.to_uppercase()).collect();
        let found = h.store.get_drawers(&as_strs(&upper)).unwrap_or_default();
        assert_eq!(found.len(), 460, "{backend:?}: every uppercase request finds its row in either spelling");
        assert_eq!(distinct(&drawer_ids(&found)), found.len(), "{backend:?}: no row is returned twice");
        let both: Vec<String> = upper.iter().chain(ids.iter()).cloned().collect();
        let repeated = h.store.get_drawers(&as_strs(&both)).unwrap_or_default();
        assert!(repeated.len() == 460 && distinct(&drawer_ids(&repeated)) == 460,
                "{backend:?}: both spellings of every id return each physical row once");
    });
}
