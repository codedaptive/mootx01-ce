// fdc_semantic_ranker/aggregate.rs — aggregate, candidate scores summed per bucket key.

use super::{AggregateBucket, FdcSemanticCandidate, AGGREGATE_CANDIDATE_LIMIT};
use std::collections::HashMap;

pub(super) fn aggregate<F>(candidates: &[FdcSemanticCandidate], key: F) -> Vec<AggregateBucket>
where
    F: Fn(&FdcSemanticCandidate) -> Option<String>,
{
    let mut scores: HashMap<String, Vec<i64>> = HashMap::new();
    for candidate in candidates {
        if let Some(bucket) = key(candidate) {
            scores.entry(bucket).or_default().push(candidate.score);
        }
    }
    let mut buckets: Vec<AggregateBucket> = scores
        .into_iter()
        .map(|(key, mut values)| {
            values.sort_by(|a, b| b.cmp(a));
            AggregateBucket {
                key,
                score: values.iter().take(AGGREGATE_CANDIDATE_LIMIT).sum(),
                count: values.len(),
            }
        })
        .collect();
    buckets.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.key.cmp(&b.key)));
    buckets
}
