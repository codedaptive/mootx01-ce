// brain/signals/default_set/default_standing_signal_names.rs — the names of
// the six always-on standing signals.

use crate::brain::signals::{
    AnomalySweepSignal, ContradictionScoutSignal, DreamingSignal, FactExtractionSignal,
    SpanEncodeSignal, VectorSimilaritySignal,
};

/// Stable names of the six always-on standing signals, in registration
/// order. The eight preference-gated signals are listed separately in
/// `preference_gated_standing_signal_names` so this count stays exact for
/// an estate that has opted out of any of them.
pub fn default_standing_signal_names() -> [&'static str; 6] {
    [
        DreamingSignal::SIGNAL_NAME,
        VectorSimilaritySignal::SIGNAL_NAME,
        ContradictionScoutSignal::SIGNAL_NAME,
        AnomalySweepSignal::SIGNAL_NAME,
        SpanEncodeSignal::SIGNAL_NAME,
        FactExtractionSignal::SIGNAL_NAME,
    ]
}
