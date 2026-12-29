//! `stable_locus_rank_rows`: Sorts a locus row slice by (event_time DESC, content DESC) before rank
//! assignment, so the rank does not depend on the order the BitmapEvaluator scan delivered the
//! rows.

use super::*;

// MARK: - Locus rank helpers

/// Sorts a locus row slice by (event_time DESC, content DESC) before rank
/// assignment, so the rank does not depend on the order the BitmapEvaluator scan
/// delivered the rows. `filed_at` never orders: in batch imports every drawer
/// shares one filed_at (the import wall-clock). `event_time` is the corpus event
/// date — deterministic and stable across runs for the same seed content.
/// `content` is the verbatim text, the final fallback for records sharing one
/// event_time (e.g. contradiction pairs). `id` (UUID) is minted fresh on each
/// import and must NOT be used as a tiebreak — it varies across runs and
/// amplifies locus drift rather than suppressing it.
pub(crate) fn stable_locus_rank_rows(mut rows: Vec<Drawer>, frontier_k: usize) -> Vec<Drawer> {
    // Event time, then content: saved time never orders.
    rows.sort_by(|a, b| {
        b.event_time
            .cmp(&a.event_time)
            .then_with(|| b.content.cmp(&a.content))
    });
    // Cap AFTER sort: truncate() on an unsorted set selects a subset by delivery
    // order rather than by the (event_time, content) key.
    rows.truncate(frontier_k);
    rows
}
