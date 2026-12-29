// brain/fact_qualification_workflow/conversation_date.rs — the drawer's event
// time as the self-selecting extractor's `conversation_date`.

/// The drawer's eventTime (epoch milliseconds, the stored authorship/event
/// clock) as the `conversation_date` the self-selecting extractor reads:
/// ISO 8601 UTC with a millisecond fraction and `Z` (the form of the
/// Swift twin `ISO8601.string(from:)`), so both ports hand
/// the extractor the same string for the same drawer. Written through the
/// public PersistenceKit codec (`timestamp::format_iso8601`, clamped to
/// 0001..9999), whose millisecond form is exactly this text.
pub(crate) fn conversation_date(event_time_ms:i64)->String {
    persistence_kit::timestamp::format_iso8601(event_time_ms)
}
