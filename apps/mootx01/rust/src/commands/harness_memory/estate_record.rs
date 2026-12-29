/// A full estate memory record, as read from `moot_memory_get`.
///
/// A v2 `moot_memory_list` row carries only `memory_id/fetch/subject/provenance`,
/// so `estate_list` collects ids across every page and completes them with
/// `estate_get_batch` (`moot_memory_get` with `memory_ids`, 50 per call).
/// `estate_get` completes a single id the same way. Both read
/// `placement.room` (location), `content`, and `state` from the full record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct EstateRecord {
    pub(super) id: String,
    pub(super) location: String,
    pub(super) content: String,
    pub(super) is_superseded: bool,
}
