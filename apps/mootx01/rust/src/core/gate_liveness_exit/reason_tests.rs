// codechi:test rit
use serving_lib::GateLivenessFailure;
use std::time::Duration;

#[test]
fn reason_uses_whole_seconds() {
    for (stalled_for, expected) in [
        (Duration::from_secs(912), "gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"),
        (Duration::from_millis(900_999), "gate-liveness: no request completed for 900s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"),
    ] {
        let failure = GateLivenessFailure {
            bound: Duration::from_secs(900),
            stalled_for,
            max_concurrent: 64,
            max_queued: 256,
        };
        assert_eq!(crate::core::gate_liveness_exit::reason(&failure), expected, "{stalled_for:?}");
    }
}
