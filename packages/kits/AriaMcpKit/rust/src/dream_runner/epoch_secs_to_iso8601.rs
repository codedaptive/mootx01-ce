//! `epoch_secs_to_iso8601`: the recall-trace window bound text for a dreaming cycle.

/// Format epoch seconds (fractional) as a recall-trace window bound: the
/// instant floored to its millisecond, `YYYY-MM-DDTHH:MM:SS.fffZ`, the form
/// `recall_trace.recalledAt` is stored and compared in (LOCUSKIT_SPEC I-7),
/// through PersistenceKit's codec. A bound truncated to the second would drop,
/// as an upper bound, the traces recalled earlier in that second.
pub fn epoch_secs_to_iso8601(epoch_secs: f64) -> String {
    persistence_kit::timestamp::format_iso8601((epoch_secs * 1000.0).floor() as i64)
}
