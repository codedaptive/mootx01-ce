use super::support::invalid;
use fact_extraction_kit::FactExtractionError;
use model_runtime_kit::WalkFailure;

pub(super) fn verified_before_load<T>(
    verify: impl FnOnce() -> Result<(), FactExtractionError>,
    load: impl FnOnce() -> Result<T, WalkFailure<FactExtractionError>>,
) -> Result<T, WalkFailure<FactExtractionError>> {
    verify().map_err(|_| WalkFailure::Failed(invalid("judge package files changed before the model loaded")))?;
    load()
}
