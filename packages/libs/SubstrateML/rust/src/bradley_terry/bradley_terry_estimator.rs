// bradley_terry/bradley_terry_estimator.rs
//
// `BradleyTerryEstimator`: Online Bradley-Terry estimator.

use std::collections::HashMap;

use substrate_types::RowId;

/// Online Bradley-Terry estimator. Maintains the strength vector
/// `w[i]` indexed by row ID. Updates via stochastic gradient
/// ascent on the BT log-likelihood per observation.
///
/// For numerical stability we parameterize in log-space:
///   theta[i] = log(w[i])
///   P(i beats j) = sigmoid(theta[i] - theta[j])
///   gradient (winner i over loser j) = (1 - sigmoid(theta_i - theta_j))
///   update: theta_i += learning_rate * grad
///           theta_j -= learning_rate * grad
#[derive(Debug, Clone)]
pub struct BradleyTerryEstimator {
    /// Log-strength per row ID. Default 0.0 ⇒ strength 1.0.
    pub theta: HashMap<RowId, f64>,
    /// Learning rate. Default 0.05 (see the `Default` impl); applied as a constant
    /// step on every observation.
    pub learning_rate: f64,
    /// L2 regularization coefficient.
    pub l2: f64,
}
