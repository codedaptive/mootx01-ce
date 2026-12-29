use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;

use super::{JsonImportBridge, JsonImportLimits};

impl JsonImportBridge {
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self {
        Self {
            coordinator,
            limits: JsonImportLimits::default(),
        }
    }

    pub fn with_limits(coordinator: Arc<Mutex<EstateCoordinator>>, limits: JsonImportLimits) -> Self {
        Self { coordinator, limits }
    }
}
