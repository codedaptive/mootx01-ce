use genius_locus_kit::{EstateCoordinator, EstateHandle};

use super::fact_extraction_key::FACT_EXTRACTION_KEY;

pub(super) fn read_switch(coordinator: &EstateCoordinator, handle: &EstateHandle) -> Result<bool, String> {
    Ok(coordinator.feature_preference(handle, FACT_EXTRACTION_KEY)?.enabled)
}
