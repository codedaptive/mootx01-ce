// codechi:test rit
//! Graph and trust lenses hydrate cross-spelled endpoints, and pick one shared
//! copy when a drawer is stored in both spellings.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::types::TypedValue;

use crate::test_support::SelectedV2Session;

use super::support::*;

fn lens_fixture(duplicate: bool) -> SelectedV2Session {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "lens anchor");
    let b = plant_swift_drawer(&session, &seed, B, "lens target");
    set_drawer_value(&session, &b, "eventTime", TypedValue::Timestamp(UPPER_EVENT));
    if duplicate { plant_duplicate(&session, &b, B); }
    // Mixed endpoints for the non-collision case; the graph preserves these
    // texts, while the drawers are stored in Swift's uppercase spelling.
    let (from, to) = if duplicate { (a, b) } else { (A.to_owned(), B.to_owned()) };
    plant_tunnel(&session, TUNNEL_1, Some(&from), Some(&to), "references", TunnelLifecycle::Active);
    session
}

fn graph_lens(session: &SelectedV2Session, tool: &str) -> serde_json::Value {
    let mut arguments = args!["wing" => "Lab", "start_date" => "2020-01-01T00:00:00Z", "end_date" => "2100-01-01T00:00:00Z"];
    if tool == "moot_lens_free_association" { arguments.extend(args!["seed_memory_id" => A]); }
    let result = session.call(tool, &arguments).expect("lens dispatch");
    assert!(is_success(&result), "lens must succeed: {result}");
    result
}

#[test]
fn lens_keystones_hydrates_cross_spelled_endpoints_with_a_window() {
    let session = lens_fixture(false);
    let result = graph_lens(&session, "moot_lens_keystones");
    let row = named_row(data(&result)["keystones"].as_array().expect("keystones"), "id", B);
    assert!(row["eventTime"].is_string(), "the target must hydrate: {result}");
}

#[test]
fn lens_constellation_hydrates_cross_spelled_endpoints_with_a_window() {
    let session = lens_fixture(false);
    let result = graph_lens(&session, "moot_lens_constellation");
    assert!(data(&result)["communities"].as_array().expect("communities").iter()
        .flat_map(|group|group.as_array().expect("community")).any(|id|id.as_str().is_some_and(|x|x.eq_ignore_ascii_case(B))),
        "the encompassing window must retain the target: {result}");
}

#[test]
fn lens_free_association_hydrates_cross_spelled_endpoints_with_a_window() {
    let session = lens_fixture(false);
    let result = graph_lens(&session, "moot_lens_free_association");
    let row = named_row(data(&result)["associations"].as_array().expect("associations"), "drawerID", B);
    assert!(row["eventTime"].is_string(), "the target must hydrate: {result}");
}

#[test]
fn lens_hydration_chooses_the_lexicographically_first_admitted_copy() {
    let session = lens_fixture(true);
    let result = graph_lens(&session, "moot_lens_free_association");
    let row = named_row(data(&result)["associations"].as_array().expect("associations"), "drawerID", B);
    assert_eq!(row["eventTime"], aria_mcp::result_composer::iso8601_flex(UPPER_EVENT),
        "the uppercase stored copy sorts first: {result}");
}

#[test]
fn trust_hydration_chooses_the_lexicographically_first_admitted_copy() {
    let session = lens_fixture(true);
    let result = session.call("moot_lens_trust_synthesis", &args!["limit" => 20]).expect("trust dispatch");
    assert!(is_success(&result), "trust must succeed: {result}");
    let rows = data(&result)["rankedIDs"].as_array().expect("rankedIDs");
    let target = named_row(rows, "id", B);
    assert_eq!(target["eventTime"], aria_mcp::result_composer::iso8601_flex(UPPER_EVENT));
    for row in rows.iter().filter(|r|r["id"].as_str().is_some_and(|x|x.eq_ignore_ascii_case(B))) {
        assert_eq!(row["eventTime"], target["eventTime"], "one shared copy selection: {result}");
    }
}
