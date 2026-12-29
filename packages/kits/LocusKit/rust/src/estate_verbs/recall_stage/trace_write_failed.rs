/// The opt-in recall-trace WRITE (`store.insert_recall_traces`) failed.
/// recall stays non-throwing and STILL returns its rows — the lost trace
/// is surfaced here so the reward sweep's missing input is observable
/// rather than silent. Distinct namespace (`recall.`, not `locus.`)
/// because this is a write-side reward-path fault, not an internal-read
/// failure that emptied the result. Byte-identical to the Swift stage name,
/// so both ports report the same string.
pub const TRACE_WRITE_FAILED: &str = "recall.trace_write_failed";
