// codechi:test zut
use super::*;
use serde_json::json;

#[test]
fn swift_sidecar_jobs_map_round_trips() {
    let data = json!({"jobs":{"job-1":{"kind":"import","planToken":"p:f","stateKind":"queued","created":"2023-11-14T22:13:20Z","sourceURL":"file:///tmp/input.json"}}});
    let sidecar: JobSidecar = serde_json::from_value(data.clone()).unwrap();
    assert_eq!(serde_json::to_value(sidecar).unwrap(), data);
}
