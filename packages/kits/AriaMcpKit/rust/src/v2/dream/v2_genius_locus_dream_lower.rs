use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

/// Production adapter over the existing matrix rebuild plus NeuronKit's
/// `DreamingDaemon::run_cycle`.  The only returned terminal state is the
/// actual receipt from that lower engine; scheduler owners may supply their
/// own lower implementation for active, already-running, or queued states.
pub struct V2GeniusLocusDreamLower {
    pub(super) coordinator: Arc<Mutex<EstateCoordinator>>,
}
