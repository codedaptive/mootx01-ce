//! `DerivationStore`: the store's type; its methods live in the sibling files.

use std::sync::Arc;
use persistence_kit::Storage;
use crate::derivations::DiscardFault;

/// Local immutable staging and accepted projection. Continuation stays in QueueKit.
pub struct DerivationStore {
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) discard_fault: Option<DiscardFault>,
}
