use crate::v2::codec::{V2DecodeResult, V2InvalidArgument};

/// A `moot_recall_temporal` `from` / `to` bound, read against the caller
/// instant accept set (`knowledge_journal::rfc3339_millis`) before temporal
/// recall sees it. A date-only `YYYY-MM-DD` must be a real calendar day and
/// passes through (recall expands it to the day's bound). An instant takes
/// no fractional seconds (recall's window is second-resolution) and is
/// handed down as `YYYY-MM-DDTHH:MM:SSZ` in UTC with its offset applied, the
/// one instant shape cognition_kit's temporal recall reads. Anything else is
/// refused at `$.from` / `$.to`.
pub(super) fn temporal_bound(raw: Option<&str>, key: &str) -> V2DecodeResult<Option<String>> {
    let Some(raw) = raw else { return Ok(None) };
    if raw.len() == 10 && crate::v2::knowledge_journal::rfc3339_millis(&format!("{raw}T00:00:00Z"), false).is_some() {
        return Ok(Some(raw.to_owned()));
    }
    // The offset can carry an accepted instant across year 0000 or 9999 in
    // UTC; temporal recall reads four-digit years only, so such a bound is
    // the caller's to fix, refused here rather than reaching recall as an
    // unavailable estate. The range is 0000-01-01 to 9999-12-31 in UTC.
    if let Some(millis) = crate::v2::knowledge_journal::rfc3339_millis(raw, false)
        .filter(|millis| (-62_167_219_200_000..253_402_300_800_000).contains(millis))
    {
        return Ok(Some(cognition_kit::temporal_recall::epoch_ms_to_iso(millis)));
    }
    Err(V2InvalidArgument::new(
        format!("$.{key}"),
        format!("Argument '{key}' must be an ISO-8601 date (YYYY-MM-DD) or instant (YYYY-MM-DDTHH:MM:SSZ)."),
    ))
}
