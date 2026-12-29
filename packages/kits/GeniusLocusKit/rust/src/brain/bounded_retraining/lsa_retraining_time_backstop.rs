// brain/bounded_retraining/lsa_retraining_time_backstop.rs — the LSA
// retrain's time backstop.

use std::time::Duration;

/// The time backstop for one retrain attempt.
pub const LSA_RETRAINING_TIME_BACKSTOP: Duration = Duration::from_secs(24 * 60 * 60);
