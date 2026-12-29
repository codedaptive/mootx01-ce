// matrix/matrix/matrix_tier/add_signed.rs — adds a signed delta to a count
// cell, dropping the cell when it reaches zero.

use std::collections::HashMap;

pub(super) fn add_signed<K: std::hash::Hash + Eq>(map: &mut HashMap<K, i64>, key: K, delta: i64) {
    let next = map.get(&key).copied().unwrap_or(0) + delta;
    if next > 0 {
        map.insert(key, next);
    } else {
        map.remove(&key);
    }
}
