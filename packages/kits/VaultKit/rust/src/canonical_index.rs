//! `CanonicalIndex`: a manifest map's stored keys by canonical key, built once
//! so each lookup is one NFC of the path instead of a scan of every key.

use crate::canonical_key::canonical_key;
use std::borrow::Cow;
use std::collections::HashMap;

/// Each canonical key to the stored key it came from. When two stored keys
/// are canonically equivalent the first given wins.
#[derive(Default)]
pub(crate) struct CanonicalIndex<'a> {
    stored: HashMap<Cow<'a, str>, &'a str>,
}

impl<'a> CanonicalIndex<'a> {
    /// The index of `keys`, a map's stored keys.
    pub(crate) fn new(keys: impl IntoIterator<Item = &'a String>) -> Self {
        let mut stored = HashMap::new();
        for key in keys {
            stored.entry(canonical_key(key)).or_insert(key.as_str());
        }
        Self { stored }
    }

    /// The stored key canonically equivalent to `key`, if there is one.
    pub(crate) fn stored_key(&self, key: &str) -> Option<&'a str> {
        self.stored.get(canonical_key(key).as_ref()).copied()
    }
}
