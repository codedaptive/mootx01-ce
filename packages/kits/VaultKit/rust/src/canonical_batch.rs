//! `canonical_batch`: one batch of keyed values as one map entry per canonical
//! key. Swift keys a batch in a `[String: _]`, whose keys compare under Unicode
//! canonical equivalence: assigning to an equivalent key keeps the first key
//! stored and takes the new value. This gives Rust the same map.

use crate::canonical_key::canonical_key;
use std::collections::{BTreeMap, HashMap};

/// `pairs` as a map in which canonically equivalent keys (equal under
/// `canonical_key`) are one entry, stored under the first such key's original
/// bytes and holding the last such value.
pub(crate) fn canonical_batch<V>(pairs: impl IntoIterator<Item = (String, V)>) -> BTreeMap<String, V> {
    let mut stored_keys: HashMap<String, String> = HashMap::new();
    let mut batch = BTreeMap::new();
    for (key, value) in pairs {
        let stored = stored_keys.entry(canonical_key(&key).into_owned()).or_insert(key);
        batch.insert(stored.clone(), value);
    }
    batch
}
