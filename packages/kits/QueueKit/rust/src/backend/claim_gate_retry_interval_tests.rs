// codechi:test zut
use std::time::Duration;

use super::CLAIM_GATE_RETRY_INTERVAL;

#[test]
fn claim_gate_retry_interval_is_200_ms() {
    assert_eq!(CLAIM_GATE_RETRY_INTERVAL, Duration::from_millis(200));
}
