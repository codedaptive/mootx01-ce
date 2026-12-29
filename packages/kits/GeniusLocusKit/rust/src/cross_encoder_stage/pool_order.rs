// pool_order: the rows in the order the pool takes them under a candidate pick.

use super::PoolRow;

/// The rows in the order the pool takes them under `pick`, every row once;
/// the caller cuts at the pool size.
///
/// - `Score`: raw score descending, ties by id ascending (the Ranker's tie
///   rule); a NaN raw score sorts below every number.
/// - `Legacy`: best lane rank ascending, ties by id ascending.
///
/// Both orders are total over distinct ids, so the result is deterministic.
pub fn pool_order(rows: &[PoolRow], pick: crate::recall_settings::CandidatePick) -> Vec<String> {
    let mut order: Vec<usize> = (0..rows.len()).collect();
    match pick {
        crate::recall_settings::CandidatePick::Legacy => {
            let best: Vec<usize> = rows.iter().map(PoolRow::best_lane_rank).collect();
            order.sort_by(|&a, &b| best[a].cmp(&best[b]).then_with(|| rows[a].id.cmp(&rows[b].id)));
        }
        crate::recall_settings::CandidatePick::Score => {
            order.sort_by(|&a, &b| {
                let (ra, rb) = (rows[a].raw, rows[b].raw);
                let by_score = match (ra.is_nan(), rb.is_nan()) {
                    (false, true) => std::cmp::Ordering::Less,
                    (true, false) => std::cmp::Ordering::Greater,
                    (true, true) => std::cmp::Ordering::Equal,
                    (false, false) => rb.partial_cmp(&ra).unwrap_or(std::cmp::Ordering::Equal),
                };
                by_score.then_with(|| rows[a].id.cmp(&rows[b].id))
            });
        }
    }
    order.into_iter().map(|i| rows[i].id.clone()).collect()
}
