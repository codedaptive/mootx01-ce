use std::sync::Arc;

use super::{configured_extraction_cycle, TypedFactExtractionCycle};

pub fn build_observed_fact_extraction_settle_cycle(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
    config_dir: Option<&std::path::Path>,
    observer: Arc<dyn fact_extraction_kit::FactExtractionObserver>,
) -> Option<TypedFactExtractionCycle> {
    configured_extraction_cycle(coord, handle, config_dir, None, true, Some(observer))
}
