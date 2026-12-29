//! The per-model float indexes of one `VectorStore`, together with the
//! charges they hold on the process-wide `ResidentMemoryLedger`
//! (PERSISTENCEKIT_SPEC I-22a).
//!
//! The map and its charges live in one type so that no code path can drop an
//! index without crediting its charge back: `remove`, `clear` and `Drop` are
//! the only ways an index leaves, and each releases on the ledger. Swift twin:
//! the `floatIndices` observer and `deinit` in `VectorStore.swift`.

use crate::engine::float_brute_force::FloatBruteForceIndex;
use persistence_kit::ResidentMemoryLedger;
use std::collections::HashMap;

mod resident_float_indices_drop;

/// Float indexes keyed by modelID, each charged on a ledger under
/// `(owner, modelID)`.
pub(crate) struct ResidentFloatIndices {
    /// The cached indexes. Presence of a model is its "built" flag.
    indices: HashMap<String, FloatBruteForceIndex>,
    /// Bytes charged on `ledger` per modelID. A model has an entry from the
    /// moment its reservation is admitted until its index is dropped or its
    /// build ends without one, so this map mirrors the ledger's charges for
    /// `owner` exactly.
    charges: HashMap<String, u64>,
    /// The ledger charged. `ResidentMemoryLedger::shared()` unless the store
    /// was given another with `VectorStore::with_resident_memory_ledger`.
    ledger: &'static ResidentMemoryLedger,
    /// This store's owner name on `ledger`: the estate ID plus a per-instance
    /// UUID, so two stores over one estate never share charges.
    owner: String,
}

impl ResidentFloatIndices {
    /// An empty map charging `ledger` under `owner`.
    pub(crate) fn new(ledger: &'static ResidentMemoryLedger, owner: String) -> Self {
        ResidentFloatIndices { indices: HashMap::new(), charges: HashMap::new(), ledger, owner }
    }

    /// The cached index for `model_id`.
    pub(crate) fn get(&self, model_id: &str) -> Option<&FloatBruteForceIndex> {
        self.indices.get(model_id)
    }

    /// The cached index for `model_id`, mutably (incremental inserts).
    pub(crate) fn get_mut(&mut self, model_id: &str) -> Option<&mut FloatBruteForceIndex> {
        self.indices.get_mut(model_id)
    }

    /// True when an index is cached for `model_id`.
    pub(crate) fn contains_key(&self, model_id: &str) -> bool {
        self.indices.contains_key(model_id)
    }

    /// The ledger this map charges, for the admission log.
    pub(crate) fn ledger(&self) -> &'static ResidentMemoryLedger {
        self.ledger
    }

    /// Charge `bytes` for `model_id` before its index is built. Returns
    /// `false`, with nothing charged, when the ledger refuses. Re-reserving a
    /// model replaces its charge rather than adding to it.
    pub(crate) fn reserve(&mut self, model_id: &str, bytes: u64) -> bool {
        if !self.ledger.reserve(&self.owner, model_id, bytes) {
            return false;
        }
        self.charges.insert(model_id.to_string(), bytes);
        true
    }

    /// Cache the index built for `model_id` under the charge `reserve` made.
    pub(crate) fn insert(&mut self, model_id: &str, index: FloatBruteForceIndex) {
        self.indices.insert(model_id.to_string(), index);
    }

    /// Credit back the charge of a build that ended without caching an index.
    /// Does nothing when an index is cached for `model_id`.
    pub(crate) fn release_unbuilt(&mut self, model_id: &str) {
        if !self.indices.contains_key(model_id) && self.charges.remove(model_id).is_some() {
            self.ledger.release(&self.owner, model_id);
        }
    }

    /// Drop the index for `model_id` and credit its charge back.
    pub(crate) fn remove(&mut self, model_id: &str) -> Option<FloatBruteForceIndex> {
        let removed = self.indices.remove(model_id);
        if self.charges.remove(model_id).is_some() {
            self.ledger.release(&self.owner, model_id);
        }
        removed
    }

    /// Drop every index and credit every charge back.
    pub(crate) fn clear(&mut self) {
        self.indices.clear();
        if !self.charges.is_empty() {
            self.charges.clear();
            self.ledger.release_all(&self.owner);
        }
    }

    /// Charge `ledger` from now on. Indexes already cached were charged on the
    /// previous ledger, so they are dropped and their charges released there;
    /// the next query rebuilds them under the new ledger. Compiled with its
    /// only caller, the test-only `VectorStore::with_resident_memory_ledger`.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn rebind(&mut self, ledger: &'static ResidentMemoryLedger) {
        self.clear();
        self.ledger = ledger;
    }
}
