/// The reason of a re-grade event that records a fact's floor and leaves its
/// access as it is: the first floor of a fact filed stricter than its source,
/// or the upgrade repair's re-derived floor ([`backfill_lax`](super::backfill_lax)).
pub fn floor_recorded_reason(source_id: &str) -> String {
    format!("filed-access floor recorded from source {source_id}")
}
