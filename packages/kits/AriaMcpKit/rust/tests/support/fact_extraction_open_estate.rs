//! The in-memory estate opener for the integration
//! `fact_extraction_without_mootai_tests`.

use std::sync::{Arc, Mutex};

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// Opens a fresh in-memory estate and returns (coord, handle) ready for testing.
pub fn open_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let registry = EstateRegistry::new_inmemory();
    (registry.coord, registry.default.handle)
}
