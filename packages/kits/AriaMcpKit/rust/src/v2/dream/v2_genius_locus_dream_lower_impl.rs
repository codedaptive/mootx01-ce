use std::sync::{Arc, Mutex};

use genius_locus_kit::EstateCoordinator;

use super::V2GeniusLocusDreamLower;

impl V2GeniusLocusDreamLower {
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self {
        Self { coordinator }
    }
}
