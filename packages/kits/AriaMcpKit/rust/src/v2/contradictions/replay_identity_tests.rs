// codechi:test rit
use super::replay_identity::replay_identity;

#[test]
fn replay_identity_matches_shared_vector() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../Tests/Conformance/aria_v2_contradiction_replay_identity.json"
    ))
    .expect("replay identity fixture must parse");
    let cases = fixture["cases"].as_array().expect("cases");
    assert_eq!(cases.len(), 4);
    for entry in cases {
        let analysis_ref = entry["analysis_ref"].as_str().expect("analysis_ref");
        let candidate_id = entry["candidate_id"].as_str().expect("candidate_id");
        let expected = entry["replay_identity"].as_str().expect("replay_identity");
        assert_eq!(replay_identity(analysis_ref, candidate_id), expected);
    }
}
