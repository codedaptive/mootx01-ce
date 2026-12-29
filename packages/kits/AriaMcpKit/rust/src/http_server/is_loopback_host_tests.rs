// codechi:test rit
use serving_lib::is_loopback_host;

/// The DNS-rebinding Host guard's grammar is pinned by a conformance fixture
/// that the Swift port reads too. Every case must agree with
/// `is_loopback_host`. Disagreements are collected and asserted once, so a
/// single run names every host the guard gets wrong.
#[test]
fn is_loopback_host_matches_the_shared_host_vectors() {
    const FIXTURE: &str = include_str!("../../../Tests/Conformance/loopback_host_vectors.json");
    let fixture: serde_json::Value =
        serde_json::from_str(FIXTURE).expect("the loopback host fixture is JSON");
    let cases = fixture["cases"].as_array().expect("the fixture has a cases array");
    // An empty or missing case list would pass the loop below vacuously, so the
    // floor is asserted before the loop runs.
    assert!(cases.len() >= 50, "the fixture must carry at least 50 cases; got {}", cases.len());

    let mut mismatches: Vec<String> = Vec::new();
    for case in cases {
        // A null host is an absent Host header. Any other value is passed
        // untrimmed: trimming is the guard's job, and the fixture pins it.
        let host: Option<String> = match &case["host"] {
            serde_json::Value::Null => None,
            serde_json::Value::String(text) => Some(text.clone()),
            other => panic!("a case host must be a string or null; got {other}"),
        };
        let expected = case["loopback"].as_bool().expect("a case loopback must be a bool");
        let actual = is_loopback_host(host.as_deref());
        if actual != expected {
            mismatches.push(format!(
                "host {host:?}: fixture says loopback={expected}, is_loopback_host returned {actual}"
            ));
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} of {} loopback host vectors disagree with is_loopback_host:\n{}",
        mismatches.len(),
        cases.len(),
        mismatches.join("\n")
    );
}
