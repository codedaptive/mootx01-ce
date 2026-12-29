/// The instant `epoch_secs` in the millisecond ISO8601 form `recall_trace.recalledAt` is stored and compared in.
pub(crate) fn recall_window_bound(epoch_secs: f64) -> String {
    genius_locus_kit::format_iso8601(substrate_types::epoch_millis::epoch_millis_from_secs(epoch_secs))
}
