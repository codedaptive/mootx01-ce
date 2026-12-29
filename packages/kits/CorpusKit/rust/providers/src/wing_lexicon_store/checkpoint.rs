//! `Checkpoint`: the counts-row blob, its default and its counted decode.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The counts-row blob. Canonical bytes, identical across ports:
/// fields declared in key order (serde writes declaration order), an absent
/// optional is omitted rather than written as null, and the pair maps are
/// `BTreeMap`s (UTF-8 byte order of the terms). Readers in both ports accept
/// either key order and either form of an absent optional.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Checkpoint {
    pub(super) dirty: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) generation: Option<String>,
    pub(super) membership_revision: String,
    pub(super) pairs: BTreeMap<String, BTreeMap<String, u64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) reason: Option<String>,
}

#[cfg(feature = "test-seams")]
thread_local! {
    /// Test seam for the cost guard: counts-row checkpoint decodes made on
    /// this thread. A source transaction's observer runs on its writer's
    /// thread, so a test reads the counter before and after one write.
    pub(super) static COUNTS_DECODES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Every checkpoint decode goes through here so the cost guard can count them
/// (the counter exists only with the `test-seams` feature).
pub(super) fn decode_checkpoint(bytes: &[u8]) -> Result<Checkpoint, serde_json::Error> {
    #[cfg(feature = "test-seams")]
    COUNTS_DECODES.with(|count| count.set(count.get() + 1));
    serde_json::from_slice(bytes)
}

impl Default for Checkpoint {
    fn default() -> Self { Self { dirty: false, generation: None, membership_revision: String::new(), pairs: BTreeMap::new(), reason: None } }
}
