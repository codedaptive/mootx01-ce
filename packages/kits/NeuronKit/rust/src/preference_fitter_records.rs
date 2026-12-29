use locus_kit::recall_trace_item::RecallTraceItem;

use crate::autonomic_governor::PREFERENCE_TRACES_WINDOW_LIMIT;
use crate::preference_cap_records::preference_cap_records;
use crate::preference_producer::{preference_outcomes, PreferenceRecord};

pub fn preference_fitter_records(traces: &[RecallTraceItem]) -> Vec<PreferenceRecord> {
    let start = traces.len().saturating_sub(PREFERENCE_TRACES_WINDOW_LIMIT);
    preference_cap_records(preference_outcomes(&traces[start..]))
}
