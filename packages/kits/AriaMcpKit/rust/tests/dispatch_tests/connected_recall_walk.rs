// codechi:test rit
//! moot_recall_connected walk filters: exportable, user-confirmed and contained.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{file_one_memory_v2_with_exportability, selected_result_ids};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

/// Shared setup for the walk-filter tests: file an anchor (with
/// optional exportability), file a walk-only target that shares no words
/// with the query, capture a tunnel target→anchor directly (the MCP link
/// tool cannot register wing names on the in-memory estate — see the bridge
/// test in connected_recall.rs), and PROVE walk reachability with an unrestricted control
/// query before any filtered assertion. A gate test whose walk never reaches
/// the target passes vacuously; the control query removes that failure mode.
fn g1_walk_fixture(
    session: &SelectedV2Session,
    anchor_content: &str,
    anchor_exportability: Option<&str>,
    target_content: &str,
    target_exportability: Option<&str>,
    control_query: &str,
) -> (String, String) {
    use locus_kit::frames::TunnelCaptureFrame;

    let file_with = |content: &str, exportability: Option<&str>| -> String {
        file_one_memory_v2_with_exportability(session, content, "recipe-tests", exportability)
    };

    // The in-memory estate ships charter-hint seed drawers and does not rank the
    // anchor pool by pure recency, so a flood-and-reorder fixture would starve the
    // walk of its seed; this small fixture is used instead. The CONTROL query below
    // proves the walk reaches the target.
    let anchor = file_with(anchor_content, anchor_exportability);
    let target = file_with(target_content, target_exportability);
    file_with("bicycle tire pressure maintenance schedule", None);

    // Direct tunnel capture with explicit wing names, exactly as the bridge
    // test does: the walk reads wing-scoped tunnels and the queries below
    // pass wing:"recipe-tests".
    let now = aria_mcp::dispatch::wall_now();
    {
        let coord = session.coord.lock().unwrap();
        let locus_estate = coord.estate_for(&session.default.handle)
            .expect("estate must be open");
        let mut tunnel_frame = TunnelCaptureFrame::new(
            "recipe-tests", "recipe-tests", "recipe-tests", "recipe-tests",
            "g1 walk gate test link", "test",
        );
        tunnel_frame.source_drawer_id = Some(target.clone());
        tunnel_frame.target_drawer_id = Some(anchor.clone());
        locus_estate.capture_tunnel(tunnel_frame, now)
            .expect("tunnel capture must succeed");
    }

    // CONTROL: unrestricted filter must reach the target through the walk.
    // If this fails the fixture is broken, not the gate.
    let control = session.call(
        "moot_recall_connected",
        &args!["query" => control_query, "wing" => "recipe-tests",
               "filter" => "unconfirmed", "limit" => 10_i64],
    ).expect("control connected recall must dispatch");
    assert!(is_success(&control), "control query should succeed; got: {control:?}");
    let control_ids = selected_result_ids(&control);
    assert!(control_ids.contains(&target.as_str()),
        "FIXTURE: the walk must reach the linked target under an \
         unrestricted filter; got IDs: {control_ids:?}");

    (anchor, target)
}

/// Gate invariant: the CALLER's filter applies to walk hydration,
/// not only to anchor recall. A non-exportable (born-private) drawer linked
/// to an exportable anchor must NOT surface its content under
/// filter:"exportable", while the exportable anchor itself must.
#[test]
fn connected_recall_walk_honors_exportable_filter() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let (_anchor, _target) = g1_walk_fixture(
        &session,
        "Roadmap review moved to Friday afternoon confirmed", Some("public"),
        "VelvetOctopus internal pricing draft numbers", None,
        "roadmap review Friday",
    );

    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "roadmap review Friday", "wing" => "recipe-tests",
               "filter" => "exportable", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("results array");
    // Over-gating check: the exportable anchor's content must be present.
    assert!(rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("Roadmap review"))),
        "exportable anchor content must be present; got: {rows:?}");
    // The private drawer's content must NOT ride in through the walk.
    assert!(!rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("VelvetOctopus"))),
        "non-exportable row content must be absent under filter:exportable; got: {rows:?}");
}

/// Gate invariant, confirmation axis: an unconfirmed drawer linked
/// to a user-confirmed anchor must NOT surface its content under
/// filter:"userConfirmed".
#[test]
fn connected_recall_walk_honors_user_confirmed_filter() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let (anchor, _target) = g1_walk_fixture(
        &session,
        "Sprint retro moved to Tuesday morning confirmed", None,
        "CrimsonNarwhal draft merger term sheet notes", None,
        "sprint retro Tuesday",
    );
    let confirm = session.call(
        "moot_confirm_memory", &args!["memory_id" => anchor.as_str()],
    ).expect("confirm must dispatch");
    assert!(is_success(&confirm), "confirm_memory should succeed; got: {confirm:?}");

    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "sprint retro Tuesday", "wing" => "recipe-tests",
               "filter" => "userConfirmed", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("results array");
    assert!(rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("Sprint retro"))),
        "confirmed anchor content must be present; got: {rows:?}");
    assert!(!rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("CrimsonNarwhal"))),
        "unconfirmed row content must be absent under filter:userConfirmed; got: {rows:?}");
}

/// Gate invariant, containment axis: a PUBLIC drawer linked to a
/// contained (born-private) anchor must NOT surface its content under
/// filter:"contained" — the inverse of the exportable test.
#[test]
fn connected_recall_walk_honors_contained_filter() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);

    let (_anchor, _target) = g1_walk_fixture(
        &session,
        "Standup notes archived for Thursday review", None,
        "AmberFalcon public changelog draft for the release", Some("public"),
        "standup notes Thursday",
    );

    let result = session.call(
        "moot_recall_connected",
        &args!["query" => "standup notes Thursday", "wing" => "recipe-tests",
               "filter" => "contained", "limit" => 10_i64],
    ).expect("connected recall must dispatch");
    assert!(is_success(&result), "connected recall should succeed; got: {result:?}");
    let rows = selected_data(&result)["results"].as_array().expect("results array");
    assert!(rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("Standup notes"))),
        "contained anchor content must be present; got: {rows:?}");
    assert!(!rows.iter().any(|row| row["subject"].as_str().is_some_and(|subject| subject.contains("AmberFalcon"))),
        "public row content must be absent under filter:contained; got: {rows:?}");
}
