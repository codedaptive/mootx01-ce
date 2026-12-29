// brain/end_of_day_tournament/group_contests.rs — groups a window's recall
// traces into tournament contests.

use std::collections::{BTreeMap, HashMap};

use locus_kit::recall_trace_item::RecallTraceItem;
use substrate_ml::bradley_terry::PreferenceObservation;
use uuid::Uuid;

use super::row_id::row_id;
use super::TournamentContests;

/// Contest bucket key: the ISO8601 string truncated to the minute
/// (`YYYY-MM-DDTHH:MM`). Trace rows carry canonical UTC ISO8601, so this
/// prefix names the minute bucket. A string too short to carry a minute
/// is its own bucket.
fn minute_bucket(recalled_at: &str) -> &str {
    recalled_at.get(..16).unwrap_or(recalled_at)
}

/// Group the window's traces into contests: traces are bucketed by minute of
/// `recalled_at` in the store's ascending order, so the first-listed drawer
/// of a bucket is the earliest trace of that minute; targets are
/// de-duplicated within a bucket; targets that are not UUID strings cannot
/// be estimator row ids and are skipped; a bucket with fewer than two
/// targets produces no observation.
pub fn group_contests(traces: &[RecallTraceItem]) -> TournamentContests {
    let mut bucket_order: Vec<&str> = Vec::new();
    let mut buckets: HashMap<&str, Vec<Uuid>> = HashMap::new();
    for trace in traces {
        let id = match Uuid::parse_str(&trace.target) {
            Ok(id) => id,
            Err(_) => continue,
        };
        let bucket = minute_bucket(&trace.recalled_at);
        let ids = buckets.entry(bucket).or_insert_with(|| {
            bucket_order.push(bucket);
            Vec::new()
        });
        if !ids.contains(&id) {
            ids.push(id);
        }
    }

    let mut observations = Vec::new();
    let mut appearances: BTreeMap<Uuid, usize> = BTreeMap::new();
    for bucket in bucket_order {
        let ids = &buckets[bucket];
        if ids.len() < 2 {
            continue;
        }
        observations.push(PreferenceObservation::new(
            row_id(ids[0]),
            ids[1..].iter().map(|id| row_id(*id)).collect(),
        ));
        for id in ids {
            *appearances.entry(*id).or_insert(0) += 1;
        }
    }
    TournamentContests { observations, appearances }
}
