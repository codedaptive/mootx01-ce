// codechi:test rit
//! Tier 5 estate: estate_ping, advisories, estate_map and estate_status.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::{is_tool_error, file_one_memory_v2};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// 8. Tier 5 — Estate
// ---------------------------------------------------------------------------

#[test]
fn estate_ping_returns_live_pong() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call("moot_estate_ping", &args![])
        .expect("estate_ping must not throw");
    assert!(is_success(&result));
    assert!(
        selected_data(&result)["state"] == serde_json::json!("mounted")
            && selected_data(&result)["build_serial"].is_string(),
        "ping must return the selected-v2 mounted state and build serial; got: {result:?}"
    );
}

/// The public dispatcher accepts an explicit build serial at construction.
#[test]
fn estate_ping_includes_injected_build_serial() {
    let session = SelectedV2Session::new_with_advisories(
        EstateRegistry::new_inmemory(), "TESTSERIAL-XYZ", "", None,
    );
    let result = session.call("moot_estate_ping", &args![]).expect("estate_ping must not throw");
    assert!(is_success(&result));
    assert!(
        selected_data(&result)["build_serial"] == serde_json::json!("TESTSERIAL-XYZ"),
        "estate_ping must echo the injected serial; got: {result:?}"
    );
}

/// a non-empty version_skew string is surfaced verbatim under a
/// `version_skew:` line in both moot_estate_ping and moot_estate_status; an
/// empty string (the common case, no skew detected) omits the field.
#[test]
fn version_skew_advisory_surfaces_when_present_and_omitted_when_absent() {
    let advisory = "plugin 1.0.15 expects binary >= 1.0.15; binary is 1.0.11 -- run `mootx01 upgrade`";

    // The two read-only tools share an estate; advisory state belongs to each session.
    let registry = EstateRegistry::new_inmemory();
    let with_skew_session = SelectedV2Session::new_with_advisories(
        registry.clone(), "SERIAL", advisory, None,
    );
    let without_skew_session = SelectedV2Session::new_with_advisories(
        registry, "SERIAL", "", None,
    );
    for tool in ["moot_estate_ping", "moot_estate_status"] {
        let with_skew = with_skew_session.call(tool, &args![]).expect("dispatch must not throw");
        assert!(
            selected_data(&with_skew)["version_skew"] == serde_json::json!(advisory),
            "{tool} must surface injected version skew; got: {with_skew:?}"
        );

        let without_skew = without_skew_session.call(tool, &args![]).expect("dispatch must not throw");
        assert!(
            selected_data(&without_skew).get("version_skew").is_none(),
            "{tool} must omit version_skew when host injected none; got: {without_skew:?}"
        );
    }
}

/// Upstream-release advisory: a wired provider's line is surfaced under an
/// `update_available:` line in both moot_estate_ping and moot_estate_status;
/// a provider answering None (up to date / probe failed — the host's advisor
/// collapses both) omits the field, mirroring version_skew's opt-in shape.
/// The no-provider default is covered implicitly by every other test in this
/// file.
#[test]
fn update_advisory_surfaces_when_wired_and_omitted_when_none() {
    use aria_mcp::dispatcher::UpdateAdvisoryProvider;
    use std::sync::Arc;
    let line = "v9.9.9 is available (installed 1.0.33) -- upgrade with `mootx01 upgrade`";
    let some_provider: UpdateAdvisoryProvider = Arc::new(move || Some(line.to_owned()));
    let none_provider: UpdateAdvisoryProvider = Arc::new(|| None);

    // Advisory providers are session-local; neither diagnostic tool mutates the estate.
    let registry = EstateRegistry::new_inmemory();
    let with_update_session = SelectedV2Session::new_with_advisories(
        registry.clone(), "SERIAL", "", Some(Arc::clone(&some_provider)),
    );
    let without_update_session = SelectedV2Session::new_with_advisories(
        registry, "SERIAL", "", Some(Arc::clone(&none_provider)),
    );
    for tool in ["moot_estate_ping", "moot_estate_status"] {
        let with_update = with_update_session.call(tool, &args![]).expect("dispatch must not throw");
        assert!(
            selected_data(&with_update)["update_available"] == serde_json::json!(line),
            "{tool} must surface the provider's update advisory; got: {with_update:?}"
        );

        let without_update = without_update_session.call(tool, &args![]).expect("dispatch must not throw");
        assert!(
            selected_data(&without_update).get("update_available").is_none(),
            "{tool} must omit update_available when provider answers None; got: {without_update:?}"
        );
    }
}

#[test]
fn estate_map_returns_taxonomy() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    file_one_memory_v2(&session, "map test content", "alpha/notes");

    let result = session.call("moot_estate_map", &args![])
        .expect("estate_map must not throw");
    assert!(is_success(&result));
    let wings = selected_data(&result)["wings"].as_array().expect("wings array");
    assert!(
        wings.iter().flat_map(|wing| wing["rooms"].as_array().into_iter().flatten())
            .any(|room| room["memory_count"].as_u64().is_some_and(|count| count >= 1)),
        "selected estate map must expose the filed memory in its room taxonomy: {wings:?}"
    );
}

#[test]
fn estate_status_unknown_estate_id_returns_invalid_params() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let result = session.call(
        "moot_estate_status",
        &args!["estate_id" => "ffffffff-ffff-ffff-ffff-ffffffffffff"],
    )
    .expect("selected-v2 unknown estate is a public refusal result");
    assert!(is_tool_error(&result));
    assert_eq!(result["structuredContent"]["error"]["code"], "estate_unavailable");
}
