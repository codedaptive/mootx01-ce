//! `degraded_line`: the degradation control line.

/// The degradation control line: `retrieval: degraded — <stage>[, <stage>…]`.
/// Stage names are the recall director's own (`GLKRecallResult.degraded_stages`),
/// in the order recorded, so the same text names the same cause on both ports.
pub fn degraded_line(stages: &[String]) -> String {
    format!("retrieval: degraded — {}", stages.join(", "))
}
