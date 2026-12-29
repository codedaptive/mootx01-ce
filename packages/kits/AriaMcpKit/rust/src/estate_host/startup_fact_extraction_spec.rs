use std::sync::Arc;

use genius_locus_kit::brain::scheduler::api::SignalSpec;
use genius_locus_kit::brain::signals::FactExtractionSignal;

pub(crate) fn startup_fact_extraction_spec(
    signal: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    cadence_secs: u64,
) -> Option<SignalSpec> {
    signal.map(|signal| FactExtractionSignal::spec_with_cadence(cadence_secs, Arc::new(move || signal())))
}
