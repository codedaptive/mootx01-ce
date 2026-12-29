// brain/end_of_day_tournament/fold_ratings.rs — folds a window's contests
// into one Bradley-Terry rating per participant.

use std::collections::HashMap;

use locus_kit::recall_rating::RecallRating;
use substrate_ml::bradley_terry::BradleyTerryEstimator;

use super::row_id::row_id;
use super::TournamentContests;

/// Estimator learning rate — cookbook §8.12.3 default.
const LEARNING_RATE: f64 = 0.05;

/// Estimator L2 coefficient — cookbook §8.12.3 default.
const L2: f64 = 0.001;

/// Fold the contests into one rating per participant. The estimator is
/// seeded from the stored ratings so strengths accumulate across passes
/// (unseen drawers start at the estimator's zero prior — the stored
/// `rating` seeds `theta` directly); a drawer's
/// stored `contests` count is carried forward and incremented by the number
/// of observations it took part in. `now_iso` stamps `updated_at`. Rows come
/// back in ascending drawer-id order.
pub fn fold_ratings(
    contests: &TournamentContests,
    stored: &[RecallRating],
    now_iso: &str,
) -> Vec<RecallRating> {
    let stored_by_id: HashMap<&str, &RecallRating> = stored
        .iter()
        .map(|rating| (rating.drawer_id.as_str(), rating))
        .collect();

    let mut estimator = BradleyTerryEstimator::new(LEARNING_RATE, L2);
    for id in contests.appearances.keys() {
        if let Some(prior) = stored_by_id.get(id.to_string().as_str()) {
            estimator.theta.insert(row_id(*id), prior.rating);
        }
    }
    estimator.observe_batch(&contests.observations);

    contests
        .appearances
        .iter()
        .map(|(id, appeared)| {
            let key = id.to_string();
            let prior_contests = stored_by_id
                .get(key.as_str())
                .map(|rating| rating.contests)
                .unwrap_or(0);
            RecallRating::new(
                key,
                estimator.strength(row_id(*id)),
                prior_contests + *appeared as i64,
                now_iso,
            )
        })
        .collect()
}
