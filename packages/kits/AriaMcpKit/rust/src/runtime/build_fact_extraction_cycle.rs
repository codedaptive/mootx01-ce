use std::sync::Arc;

use super::{configured_extraction_cycle, TypedFactExtractionCycle};

pub fn build_fact_extraction_cycle(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
    config_dir: Option<&std::path::Path>,
    secret: Option<&str>,
) -> Option<TypedFactExtractionCycle> {
    configured_extraction_cycle(coord, handle, config_dir, secret, false, None)
}
