//! `ContentHashProvider`: the injected callback that hashes a row.

use crate::types::{RowKey, TypedValue};
use std::collections::BTreeMap;
use substrate_types::content_hash::ContentHash;

/// Callback that computes a ContentHash for a row's values.
///
/// The supplier (typically LocusKit) imports substrate-lib and calls
/// `MerkleHash::leaf` or an accelerated kernel variant. PersistenceKit
/// stores the result and emits a `DirtyChainEvent` — it never imports
/// a hash implementation directly.
pub type ContentHashProvider =
    Box<dyn Fn(&str, RowKey, &BTreeMap<String, TypedValue>) -> ContentHash + Send + Sync>;
