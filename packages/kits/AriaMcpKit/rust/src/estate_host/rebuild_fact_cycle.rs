use std::path::Path;
use std::sync::{Arc, Mutex};

use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::fact_cycle::FactCycle;
use super::record_fact_cycle::record_fact_cycle;
use crate::runtime::build_fact_extraction_cycle;

pub fn rebuild_fact_cycle(
    coord: &Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    config_dir: Option<&Path>,
    slot: &Mutex<Option<FactCycle>>,
    secret: Option<&str>,
) -> Option<FactCycle> {
    let built = build_fact_extraction_cycle(coord, handle, config_dir, secret);
    if built.is_none() {
        if let Ok(mut coordinator) = coord.lock() {
            coordinator.unregister_fact_extractor(&handle);
        }
    }
    record_fact_cycle(slot, built)
}
