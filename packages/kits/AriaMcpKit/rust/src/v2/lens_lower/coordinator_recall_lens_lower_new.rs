//! `CoordinatorRecallLensLower::new`.

use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::CoordinatorRecallLensLower;

impl CoordinatorRecallLensLower {
    /// Build the lower over `coordinator`. `comparison_peers` are the handles of
    /// the registered peer estates, the only candidates for a comparison lens's
    /// `comparison_estate_id`; pass an empty list when no peer is registered.
    pub fn new(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        comparison_peers: Vec<genius_locus_kit::handle::EstateHandle>,
    ) -> Self {
        Self { coordinator, comparison_peers, maximum_sensitivity: None }
    }
}
