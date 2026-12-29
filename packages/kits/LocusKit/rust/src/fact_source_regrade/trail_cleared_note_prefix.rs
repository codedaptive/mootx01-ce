/// The start of the note appended to the reason of a repair event
/// ([`backfill_lax`](super::backfill_lax)) whose floor, read against the source at filing
/// ([`source_access_at`](super::source_access_at)), leaves unfloored a field the reading against the
/// source today would have floored (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
/// Upgrade). The cleared fields follow,
/// named by [`trail_cleared_fields`](super::trail_cleared_fields) and joined by `", "`
/// ([`trail_cleared_note`](super::trail_cleared_note)). The repair trusts the estate's audit log here;
/// this note lets a repair that floors every field stricter than either reading
/// find these facts without re-reading the trail (LOCUSKIT_SPEC §
/// FACT_SOURCE_REGRADE, Upgrade). Never
/// on the same event as [`FLOOR_READ_TODAY_NOTE`](super::FLOOR_READ_TODAY_NOTE).
pub const TRAIL_CLEARED_NOTE_PREFIX: &str = "; floor fields cleared by the source's audit trail at filing: ";
