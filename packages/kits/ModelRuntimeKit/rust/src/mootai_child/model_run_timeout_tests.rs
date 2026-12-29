// codechi:test zut
use std::time::Duration;
use super::model_run_timeout::model_run_timeout;

#[test]
fn model_run_timeout_rows() {
    for (predictions, seconds) in [(0, 40), (1, 40), (2, 70), (8, 250), (3000, 86_410)] {
        assert_eq!(model_run_timeout(predictions), Duration::from_secs(seconds), "{predictions}");
    }
}
