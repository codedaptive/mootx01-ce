use std::time::Duration;
use super::EXCHANGE_GRACE;

pub const PREDICTION_BOUND: Duration = Duration::from_secs(30);

const LONGEST_RUN: Duration = Duration::from_secs(86_400);

pub fn model_run_timeout(predictions: usize) -> Duration {
    let run = u32::try_from(predictions.max(1)).ok().and_then(|count| PREDICTION_BOUND.checked_mul(count))
        .map_or(LONGEST_RUN, |run| run.min(LONGEST_RUN));
    run + EXCHANGE_GRACE
}
