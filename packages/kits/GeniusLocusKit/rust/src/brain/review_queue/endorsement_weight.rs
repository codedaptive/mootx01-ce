// brain/review_queue/endorsement_weight.rs — the endorsement weight that
// ranks the review queue.

use super::model_family;

/// Endorsement weight: distinct-endorser count + 1.0 when the endorser
/// set spans ≥ 2 distinct model families. Feeds queue RANKING ONLY —
/// no weight threshold activates anything.
pub fn endorsement_weight(endorser_ids: &[&str]) -> f64 {
    let distinct: std::collections::HashSet<&str> = endorser_ids.iter().copied().collect();
    let families: std::collections::HashSet<&str> =
        distinct.iter().map(|id| model_family(id)).collect();
    distinct.len() as f64 + if families.len() >= 2 { 1.0 } else { 0.0 }
}
