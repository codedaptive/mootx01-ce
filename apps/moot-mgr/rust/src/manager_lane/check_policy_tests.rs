// codechi:test zit
use super::check_policy::check_policy;
use super::manager_lane_error::ManagerLaneError;
use super::parse_server_first::parse_server_first;
use super::scram_vectors_tests_support::{text, vectors};
use super::server_first::ServerFirst;

#[test]
fn iteration_policy_refuses_count_past_u32_as_weak_verifier() {
    let first = parse_server_first("r=abcX,s=c2FsdA==,i=4294967296", "abc").unwrap();
    assert_eq!(check_policy(&first), Err(ManagerLaneError::WeakVerifier));
}

#[test]
fn iteration_policy() {
    let v = vectors();
    let v = &v["iterationPolicy"];
    for (group, accepted) in [("refused", false), ("accepted", true)] {
        for raw in v[group].as_array().unwrap() {
            let raw = text(raw);
            let iterations = raw.rsplit_once("i=").unwrap().1.parse().unwrap();
            let first = ServerFirst { raw: raw.to_owned(), nonce: "abcX".into(), salt: b"salt".to_vec(), iterations };
            let result = check_policy(&first);
            if accepted { assert_eq!(result, Ok(())); }
            else { assert_eq!(result, Err(ManagerLaneError::WeakVerifier)); }
        }
    }
}
