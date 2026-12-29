// brain/review_queue/entry_for.rs — builds one review-queue entry from a
// proposed tunnel and its ledger.

use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_review_ledger::TunnelReviewLedger;
use persistence_kit::timestamp::format_iso8601_whole_seconds;

use super::{endorsement_weight, ReviewQueueEntry};

/// Build one queue entry from a proposed tunnel and its parsed ledger.
/// Tier comes from the label family
/// (`conflict_projection_sweep::rejection_tier_of_label`); labels
/// outside the families rank in band 3 (weakest). `filed_at` is the
/// tunnel's epoch-millisecond filing instant.
pub fn entry_for(tunnel: &Tunnel, ledger: &TunnelReviewLedger) -> ReviewQueueEntry {
    let endorsers: Vec<&str> = ledger.endorsements.iter().map(|e| e.by.as_str()).collect();
    ReviewQueueEntry {
        tunnel_id: tunnel.id.clone(),
        tier: crate::brain::conflict_projection_sweep::rejection_tier_of_label(&tunnel.label)
            .unwrap_or(3),
        contested: tunnel.is_contested(),
        weight: endorsement_weight(&endorsers),
        recency_iso: ledger
            .latest_activity_iso()
            .map(str::to_string)
            .unwrap_or_else(|| format_iso8601_whole_seconds(tunnel.filed_at)),
    }
}
