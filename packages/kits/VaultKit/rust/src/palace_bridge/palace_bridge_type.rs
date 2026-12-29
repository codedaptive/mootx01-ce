use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;

use crate::mem_palace_chroma_adapter::MemPalaceImportLimits;

pub struct PalaceBridge {
    pub(super) coordinator: Arc<Mutex<EstateCoordinator>>,
    pub(super) limits: MemPalaceImportLimits,
}

impl PalaceBridge {
    pub fn new(coordinator: Arc<Mutex<EstateCoordinator>>) -> Self {
        Self {
            coordinator,
            limits: MemPalaceImportLimits::default(),
        }
    }

    pub fn with_limits(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        limits: MemPalaceImportLimits,
    ) -> Self {
        Self { coordinator, limits }
    }
}
