// brain/review_queue/rank.rs — the review queue's total, deterministic order.

use super::ReviewQueueEntry;

/// Rank queue entries: tier ascending; within a tier band contested
/// first, then weight descending, then recency descending, then tunnel
/// id ascending (total, deterministic order).
pub fn rank(mut entries: Vec<ReviewQueueEntry>) -> Vec<ReviewQueueEntry> {
    entries.sort_by(|a, b| {
        a.tier
            .cmp(&b.tier)
            .then_with(|| b.contested.cmp(&a.contested))
            .then_with(|| {
                b.weight
                    .partial_cmp(&a.weight)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| b.recency_iso.cmp(&a.recency_iso))
            .then_with(|| a.tunnel_id.cmp(&b.tunnel_id))
    });
    entries
}
