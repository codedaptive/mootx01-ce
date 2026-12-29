// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! `SetupControlRouter`: the setup control port's request checks, the
//! challenge route and the open route.
//!
//! Integration group: its setup challenge is a file in a temporary directory.

use mootx01_cli::community::manager_lane::SetupControlRouter;
use mootx01_cli::community::manager_lane::SetupChallenge;
use mootx01_cli::community::manager_lane::LaneHttpRequest;
use mootx01_cli::community::manager_lane::LaneHttpResponse;
use mootx01_cli::community::manager_lane::InMemoryVerifierStore;
use mootx01_cli::community::manager_lane::ManagerLaneGate;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};
use tempfile::tempdir;

const CHALLENGE: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE";
const CHALLENGE_PATH: &str = "/manager/setup-window/challenge";
const OPEN_PATH: &str = "/manager/setup-window/open";
fn request(method: &str, path: &str, body: &str) -> LaneHttpRequest {
    LaneHttpRequest { method: method.into(), path: path.into(), headers: BTreeMap::new(), body: body.as_bytes().to_vec(), truncated: false }
}
fn router(dir: &std::path::Path, challenge_random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>, gate_random: Arc<dyn Fn(usize) -> Vec<u8> + Send + Sync>) -> SetupControlRouter {
    let clock = Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_000));
    let challenge = Arc::new(SetupChallenge::new(dir, challenge_random).unwrap());
    let gate = Arc::new(ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1, clock.clone(), gate_random));
    SetupControlRouter::new(challenge, gate, clock)
}
fn standard(dir: &std::path::Path) -> SetupControlRouter {
    router(dir, Arc::new(|n| vec![1; n]), Arc::new(|n| vec![0; n]))
}
fn error(response: LaneHttpResponse, status: u16, body: &str) {
    assert_eq!(response.status, status);
    assert_eq!(response.body, body.as_bytes());
}

#[test]
fn origin_precedes_host_and_truncation() {
    let dir = tempdir().unwrap();
    let mut req = request("POST", CHALLENGE_PATH, "");
    req.headers.insert("origin".into(), "https://example.test".into());
    req.headers.insert("host".into(), "evil.example".into());
    req.truncated = true;
    error(standard(dir.path()).route(&req), 403, r#"{"error":"forbidden_origin"}"#);
}
#[test]
fn non_loopback_host_precedes_truncation() {
    let dir = tempdir().unwrap();
    let mut req = request("POST", CHALLENGE_PATH, "");
    req.headers.insert("host".into(), "evil.example".into());
    req.truncated = true;
    error(standard(dir.path()).route(&req), 421, r#"{"error":"misdirected_request"}"#);
}
#[test]
fn truncated_body_is_413() {
    let dir = tempdir().unwrap();
    let mut req = request("POST", CHALLENGE_PATH, ""); req.truncated = true;
    error(standard(dir.path()).route(&req), 413, r#"{"error":"payload_too_large"}"#);
}
#[test]
fn challenge_response_is_204_and_contains_no_secret() {
    let dir = tempdir().unwrap();
    let response = standard(dir.path()).route(&request("POST", CHALLENGE_PATH, ""));
    assert_eq!(response.status, 204);
    assert!(response.body.is_empty());
    assert!(response.headers.iter().all(|(name, value)| !name.contains(CHALLENGE) && !value.contains(CHALLENGE) && !name.eq_ignore_ascii_case("authorization")));
    assert_eq!(std::fs::read_to_string(dir.path().join("manager-lane-setup.challenge")).unwrap(), CHALLENGE);
}
#[test]
fn challenge_rejects_nonempty_body() {
    let dir = tempdir().unwrap();
    error(standard(dir.path()).route(&request("POST", CHALLENGE_PATH, "{}")), 400, r#"{"error":"bad_request"}"#);
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
}
#[test]
fn short_draw_is_unavailable() {
    let dir = tempdir().unwrap();
    let r = router(dir.path(), Arc::new(|_| vec![1; 31]), Arc::new(|n| vec![0; n]));
    error(r.route(&request("POST", CHALLENGE_PATH, "")), 503, r#"{"error":"unavailable"}"#);
}
#[test]
fn write_failure_is_unavailable() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    std::fs::remove_dir(dir.path()).unwrap();
    error(r.route(&request("POST", CHALLENGE_PATH, "")), 503, r#"{"error":"unavailable"}"#);
}
#[test]
fn valid_challenge_opens_gate_and_returns_only_code() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    assert_eq!(r.route(&request("POST", CHALLENGE_PATH, "")).status, 204);
    let response = r.route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#)));
    assert_eq!(response.status, 200);
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&response.body).unwrap(), serde_json::json!({"code":"0000000000"}));
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
}
#[test]
fn missing_challenge_is_setup_refused() {
    let dir = tempdir().unwrap();
    error(standard(dir.path()).route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#))), 403, r#"{"error":"setup_refused"}"#);
}
#[test]
fn wrong_challenge_is_setup_refused_and_consumed() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    assert_eq!(r.route(&request("POST", CHALLENGE_PATH, "")).status, 204);
    error(r.route(&request("POST", OPEN_PATH, r#"{"challenge":"wrong"}"#)), 403, r#"{"error":"setup_refused"}"#);
    error(r.route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#))), 403, r#"{"error":"setup_refused"}"#);
}
#[test]
fn lapsed_challenge_is_setup_refused() {
    let dir = tempdir().unwrap();
    let time = Arc::new(std::sync::Mutex::new(UNIX_EPOCH + Duration::from_secs(1_000)));
    let clock = { let time = time.clone(); Arc::new(move || *time.lock().unwrap()) };
    let challenge = Arc::new(SetupChallenge::new(dir.path(), Arc::new(|n| vec![1; n])).unwrap());
    let gate = Arc::new(ManagerLaneGate::new(Arc::new(InMemoryVerifierStore::default()), 1, clock.clone(), Arc::new(|n| vec![0; n])));
    let r = SetupControlRouter::new(challenge, gate, clock);
    assert_eq!(r.route(&request("POST", CHALLENGE_PATH, "")).status, 204);
    *time.lock().unwrap() += Duration::from_secs(10);
    error(r.route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#))), 403, r#"{"error":"setup_refused"}"#);
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
}
#[test]
fn malformed_open_body_is_bad_request() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    for body in ["", "[]", "{}", r#"{"challenge":7}"#, r#"{"challenge":"x","extra":1}"#, r#"{"challenge":"x","challenge":"y"}"#] {
        error(r.route(&request("POST", OPEN_PATH, body)), 400, r#"{"error":"bad_request"}"#);
    }
}
#[test]
fn gate_random_failure_is_unavailable() {
    let dir = tempdir().unwrap();
    let r = router(dir.path(), Arc::new(|n| vec![1; n]), Arc::new(|_| vec![]));
    assert_eq!(r.route(&request("POST", CHALLENGE_PATH, "")).status, 204);
    error(r.route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#))), 503, r#"{"error":"unavailable"}"#);
}
#[test]
fn other_paths_including_lane_routes_are_not_found_even_with_token() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    for path in ["/manager/setup", "/api/lattice", "/other"] {
        let mut req = request("POST", path, "");
        req.headers.insert("authorization".into(), "Bearer arbitrary".into());
        error(r.route(&req), 404, r#"{"error":"not_found"}"#);
    }
}
#[test]
fn non_post_methods_on_control_paths_are_405() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    for path in [CHALLENGE_PATH, OPEN_PATH] {
        for method in ["GET", "PUT", "DELETE"] {
            assert_eq!(r.route(&request(method, path, "")).status, 405);
        }
    }
}
#[test]
fn bearer_token_does_not_replace_challenge() {
    let dir = tempdir().unwrap();
    let mut req = request("POST", OPEN_PATH, r#"{"challenge":"wrong"}"#);
    req.headers.insert("authorization".into(), "Bearer arbitrary".into());
    error(standard(dir.path()).route(&req), 403, r#"{"error":"setup_refused"}"#);
}
#[test]
fn malformed_open_body_consumes_held_challenge() {
    let dir = tempdir().unwrap();
    let r = standard(dir.path());
    assert_eq!(r.route(&request("POST", CHALLENGE_PATH, "")).status, 204);
    error(r.route(&request("POST", OPEN_PATH, r#"{"challenge":7}"#)), 400, r#"{"error":"bad_request"}"#);
    assert!(!dir.path().join("manager-lane-setup.challenge").exists());
    error(r.route(&request("POST", OPEN_PATH, &format!(r#"{{"challenge":"{CHALLENGE}"}}"#))), 403, r#"{"error":"setup_refused"}"#);
}
