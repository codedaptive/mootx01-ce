// preference_producer_parity.rs
//
// Conformance + behaviour coverage for the preference PRODUCER. The producer is
// the cadence wrapper (governor duty `preference_duty`) that fills the recall
// `preference` score column by fitting per-drawer Bradley-Terry preference
// strengths and registering the PreferenceStore that the matrixAware/unionBest
// recall reads. It is the sibling of the graph-centrality producer.
//
// Proofs:
//   - faithful-wrapper: preference_outcomes + compute_preference_scores equal a
//     DIRECT neuron_kit::learned_preference call on the same records;
//   - structure sanity: an endorsed drawer outranks a dismissed one;
//   - outcome shaping: surfaced+used → endorsement, surfaced+passed → dismissal;
//   - totality: an estate with no recall traces yields an empty store;
//   - cadence: the producer fires on the first tick and respects its interval;
//   - end-to-end: after a tick, a unionBest+matrixAware recall reads a non-zero
//     `preference` column for an endorsed drawer (proving registration on the
//     coordinator).
//
// The tests live in `preference_producer_parity/`; `support.rs` holds the pinned
// clock and the capture, recall, pick, store and governor harness.

mod support;
mod producer_store;
mod cadence;
mod recall_column;
