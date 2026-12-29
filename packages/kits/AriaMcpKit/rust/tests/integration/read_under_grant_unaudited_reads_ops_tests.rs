//! Grant-protected tunnel, timeline and fact-filing paths share a real estate and faulting audit storage.
use serde_json::json;

use crate::first_party_call_support::args;

use super::read_under_grant_failing_storage::{fixture_session, arm_grant, endpoint_fixture, assert_endpoint_audits};
use super::read_under_grant_unaudited_reads_tests::{seed_three, assert_served};

#[test]
fn connection_map_and_proposals_hide_tunnel_whose_endpoint_audit_fails() {
    for proposed in [false, true] {
        let (session, storage, a, b, c) = endpoint_fixture(proposed);
        // Depth 2 walks back through the passing endpoint, so its row is written once across hops.
        let (tool, arguments) = if proposed { ("moot_connection_proposals", json!({})) } else { ("moot_connection_map", json!({"memory_id": c, "depth": 2})) };
        let reply = session.call(tool, &args(arguments)).unwrap();
        assert_served(&reply, &a, &b, &c);
        assert_endpoint_audits(storage.as_ref(), &a, &b);
    }
}

#[test]
fn fact_timeline_hides_fact_whose_source_audit_fails() {
    let (session, storage, failed) = fixture_session();
    let [a, b, c] = seed_three(&session, "0");
    let facts: Vec<String> = [&a, &b, &c].into_iter().enumerate().map(|(index, id)| {
        let filed = session.call("moot_file_fact", &args(json!({"subject": "KettleGrantFact", "predicate": "descaled", "object": format!("fixture-{index}"), "source_memory_id": id}))).unwrap();
        filed["structuredContent"]["data"]["fact_id"].as_str().unwrap().to_owned()
    }).collect();
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    let reply = session.call("moot_fact_timeline", &args(json!({"subject": "KettleGrantFact"}))).unwrap();
    assert_served(&reply, &facts[0], &facts[1], &facts[2]);
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}

#[test]
fn file_fact_refuses_source_whose_audit_fails_and_writes_nothing() {
    let (session, storage, failed) = fixture_session();
    let [a, b, _] = seed_three(&session, "0");
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    let codes: Vec<_> = [&a, &b].into_iter().map(|id| {
        let reply = session.call("moot_file_fact", &args(json!({"subject": "KettleGrantFact", "predicate": "filed", "object": "fixture", "source_memory_id": id}))).unwrap();
        reply["structuredContent"]["error"]["code"].as_str().map(str::to_owned)
    }).collect();
    assert_eq!(codes, vec![Some("source_unavailable".to_owned()), None]);
    let filed = session.coord.lock().unwrap().recall_kg_fact_timeline(&session.default.handle, Some("KettleGrantFact")).unwrap();
    assert_eq!(filed.iter().map(|fact| fact.source_drawer_id.as_str()).collect::<Vec<_>>(), vec![b.as_str()]);
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}
