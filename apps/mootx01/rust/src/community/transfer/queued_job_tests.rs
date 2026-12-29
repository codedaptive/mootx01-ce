// codechi:test zut
use serde_json::json;

use super::queued_job;

#[test]
fn a_queued_job_carries_only_the_four_required_keys() {
    let job = queued_job("export", "plan:fingerprint", 1_700_000_000_999);
    assert_eq!(
        serde_json::to_value(&job).unwrap(),
        json!({"kind":"export","planToken":"plan:fingerprint","stateKind":"queued","created":"2023-11-14T22:13:20Z"})
    );
}
