//! `EstateCoordinator::stored_fact_confidence_floor`: The estate's fact confidence floor as the
//! preferences table holds it: `None` when the row is absent (the floor is unset, so the active
//! extractor's `default_confidence_floor`, a judge package's `default_cut`, applies before the
//! default), else the stored value.

use super::*;

impl EstateCoordinator {
    /// The estate's fact confidence floor as the preferences table holds it:
    /// `None` when the row is absent (the floor is unset, so the active extractor's
    /// `default_confidence_floor`, a judge package's `default_cut`, applies
    /// before the default), else the stored value. A row that is present but
    /// unreadable, unparseable or outside [0, 1] counts as set and reads as
    /// `DEFAULT_CONFIDENCE_FLOOR`, fail-quiet as
    /// `provisioned_fact_confidence_floor`.
    pub fn stored_fact_confidence_floor(&self, handle: &EstateHandle) -> Result<Option<f64>, VerbDispatchError> {
        let table = self.verb_preference_table(handle)?;
        let raw = match table.setting(crate::FACT_CONFIDENCE_FLOOR_KEY) {
            Ok(None) => return Ok(None),
            Ok(Some(raw)) => raw,
            Err(_) => return Ok(Some(fact_extraction_kit::DEFAULT_CONFIDENCE_FLOOR)),
        };
        Ok(Some(raw.parse::<f64>().ok()
            .and_then(|value| fact_extraction_kit::validated_confidence_floor(value).ok())
            .unwrap_or(fact_extraction_kit::DEFAULT_CONFIDENCE_FLOOR)))
    }
}
