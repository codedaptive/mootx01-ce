// bradley_terry/bradley_terry_estimator_impl.rs
//
// Inherent impl of `BradleyTerryEstimator`.

use std::collections::HashMap;

use substrate_types::RowId;

use super::sigmoid::sigmoid;
use super::{BradleyTerryEstimator, PreferenceObservation};

impl BradleyTerryEstimator {
    pub fn new(learning_rate: f64, l2: f64) -> Self {
        assert!(learning_rate > 0.0, "learning rate must be positive");
        assert!(l2 >= 0.0, "L2 must be non-negative");
        Self {
            theta: HashMap::new(),
            learning_rate,
            l2,
        }
    }

    /// Apply a single preference observation. Updates theta for
    /// the winner and all losers; cost is O(|losers|).
    pub fn observe(&mut self, obs: &PreferenceObservation) {
        let winner_theta = *self.theta.get(&obs.winner_id).unwrap_or(&0.0);
        // Apply winner and loser updates sequentially: each
        // iteration reuses the running winner_new value so
        // multiple losers in one observation are applied in order.
        let mut winner_new = winner_theta;
        let losers_clone = obs.losers.clone();
        for loser_id in losers_clone {
            let loser_theta = *self.theta.get(&loser_id).unwrap_or(&0.0);
            let p_winner_beats_loser = sigmoid(winner_new - loser_theta);
            let grad = obs.weight * (1.0 - p_winner_beats_loser);
            // Winner up; loser down. L2 regularization toward 0.
            winner_new = winner_new
                + self.learning_rate * grad
                - self.learning_rate * self.l2 * winner_new;
            let new_loser = loser_theta
                - self.learning_rate * grad
                - self.learning_rate * self.l2 * loser_theta;
            self.theta.insert(loser_id, new_loser);
        }
        self.theta.insert(obs.winner_id, winner_new);
    }

    /// Apply a batch of observations in order.
    pub fn observe_batch(&mut self, observations: &[PreferenceObservation]) {
        for obs in observations {
            self.observe(obs);
        }
    }

    /// Current strength `w[i] = exp(theta[i])`. Stronger ⇒
    /// surfaces higher in future ranked recalls.
    pub fn strength(&self, row_id: RowId) -> f64 {
        let t = *self.theta.get(&row_id).unwrap_or(&0.0);
        t.exp()
    }

    /// Probability that row `a` would beat row `b` in a pairwise
    /// preference, per the current model.
    pub fn probability_beats(&self, a: RowId, b: RowId) -> f64 {
        let ta = *self.theta.get(&a).unwrap_or(&0.0);
        let tb = *self.theta.get(&b).unwrap_or(&0.0);
        sigmoid(ta - tb)
    }
}
