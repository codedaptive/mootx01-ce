use persistence_kit::storage::Storage;
use std::sync::{Arc, Mutex};
use substrate_types::hlc::HLCGenerator;

/// Storage for the estate's containment tree.
///
/// Constructed over an `Arc<dyn Storage>` whose LocusKit schema has
/// already been opened. The HLC generator is interior-mutable because
/// `send()` mutates and the store methods take `&self`.
pub struct NodeStore {
    pub(crate) storage: Arc<dyn Storage>,
    pub(super) hlc: Mutex<HLCGenerator>,
}
