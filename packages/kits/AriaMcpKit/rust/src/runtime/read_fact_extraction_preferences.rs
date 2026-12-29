use std::sync::Arc;

use crate::server::redact_estate_secret;

pub(super) fn read_fact_extraction_preferences(
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: &genius_locus_kit::EstateHandle,
    secret: Option<&str>,
) -> Option<(bool, genius_locus_kit::EstatePreferenceValue)> {
    let coord_guard = match coord.lock() {
        Ok(guard) => guard,
        Err(error) => {
            eprintln!(
                "AriaResident: the estate coordinator is unavailable ({}); no extractor is available, so signal 14 is inactive",
                redact_estate_secret(&error.to_string(), secret)
            );
            return None;
        }
    };
    let notices = coord_guard
        .provisioned_preference(handle, genius_locus_kit::EstatePreferenceKey::FactExtraction)
        .map_or(true, |master| master != genius_locus_kit::EstatePreferenceValue::Off);
    match coord_guard
        .provisioned_preference(handle, genius_locus_kit::EstatePreferenceKey::FactExtractor)
    {
        Ok(setting) => Some((notices, setting)),
        Err(error) => {
            eprintln!(
                "AriaResident: the fact_extractor preference is unreadable ({})",
                redact_estate_secret(&format!("{error:?}"), secret)
            );
            if notices {
                eprintln!("AriaResident: no extractor is available, so signal 14 is inactive");
            }
            None
        }
    }
}
