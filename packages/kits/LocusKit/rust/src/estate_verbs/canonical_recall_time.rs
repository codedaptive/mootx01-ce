use crate::error::LocusKitError;
// `recalled_at` on recall-trace rows is TEXT, written through the public
// PersistenceKit codec (LOCUSKIT_SPEC I-7).
use persistence_kit::timestamp::{
    format_iso8601, parse_iso8601, MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS,
};

/// The one text form of `recall_trace.recalledAt` and of every bound compared
/// against it: `YYYY-MM-DDTHH:MM:SS.fffZ` (`format_iso8601`), the text the spec
/// fixes (LOCUSKIT_SPEC I-7). The comparison is on TEXT, and
/// `...:00.500Z` sorts before `...:00Z`, so a whole-second bound or row would
/// put a row at a window's edge second on the wrong side of it.
///
/// The recall-trace API takes strings, so the `Estate` verbs parse every
/// `recalled_at` and bound here and write it back in the millisecond form.
/// That keeps the instant the text names: a whole-second text names its
/// second's start, so as an upper bound it drops the traces recalled later in
/// that second. Producers therefore write full-precision milliseconds
/// themselves where they hold the instant (the GLK recall trace write and its
/// tournament window, NeuronKit's `recall_window_bound`, AriaMcpKit's dreaming
/// and reward-mark windows); the GLK consolidation sweep's clock is whole
/// seconds by its API (`now: i64` seconds), so its bound is that second's
/// start. This is the boundary that guarantees the form whatever a caller
/// passes. Text that is not RFC 3339 is `InvalidContent` naming `what`.
///
/// An instant outside 0001-9999 is clamped here, quietly, before formatting:
/// callers pass `0000-01-01T00:00:00Z` as an open lower bound, and
/// `format_iso8601` would otherwise log a clamp warning on every dreaming tick
/// for a value that is not bad data.
pub(super) fn canonical_recall_time(text: &str, what: &str) -> Result<String, LocusKitError> {
    parse_iso8601(text)
        .map(|ms| format_iso8601(ms.clamp(MIN_ROUND_TRIP_MS, MAX_ROUND_TRIP_MS)))
        .ok_or_else(|| {
            LocusKitError::InvalidContent(format!(
                "recall trace {what} is not an RFC 3339 timestamp: {text:?}"
            ))
        })
}
