use super::JsonSeedRecord;

/// The fields that make a stored row "this seed record": `content`, `kind`,
/// `event_time` (to the millisecond), the wing and room it is filed under,
/// and the `subject` when BOTH sides carry one. These are what the import
/// writes from the record that define what the record says and where it
/// lives. Not compared: sensitivity and exportability (the estate owner may
/// reclassify a drawer without changing what it says), `capture_date` (it is
/// the ingest clock, not content), and a stored subject when the seed has
/// none (the backfill lane may have written one). The wing is compared only
/// when the seed or the caller names one; otherwise the estate default wing
/// applied at capture and any wing is accepted. Wing and room names compare
/// the way the node tree matches them (`Node::normalize_lookup_name`).
///
/// Returns `None` when `stored` is `record` as the seed says it, else the
/// name of the first differing field. The names are pinned byte-identical
/// across ports.
pub fn first_mismatch(
    record: &JsonSeedRecord,
    stored: &locus_kit::drawer::Drawer,
    names: Option<&(String, String)>,
    default_wing: Option<&str>,
) -> Option<&'static str> {
    use locus_kit::node::Node;
    // A withdrawn, erased or superseded row is not "the record is present":
    // skipping it would report a tombstoned record as imported.
    if stored.tombstoned_at.is_some() || !stored.is_currently_believed() {
        return Some("row state (withdrawn or erased)");
    }
    if stored.content != record.content {
        return Some("content");
    }
    if stored.content_kind() != record.kind {
        return Some("kind");
    }
    if stored.event_time != record.event_time_ms {
        return Some("event time");
    }
    let (stored_wing, stored_room) = names?;
    if let Some(wing) = record.wing.as_deref().or(default_wing) {
        if Node::normalize_lookup_name(wing) != Node::normalize_lookup_name(stored_wing) {
            return Some("wing");
        }
    }
    if Node::normalize_lookup_name(&record.room) != Node::normalize_lookup_name(stored_room) {
        return Some("room");
    }
    if let (Some(seed_subject), Some(stored_subject)) = (&record.subject, &stored.subject) {
        if seed_subject != stored_subject {
            return Some("subject");
        }
    }
    None
}
