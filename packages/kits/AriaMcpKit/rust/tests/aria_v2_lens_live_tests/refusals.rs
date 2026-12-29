// codechi:test rit
use std::collections::BTreeMap;

use crate::test_support;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use test_support::SelectedV2Session;

/// The selected door rejects malformed public lens arguments before a lower
/// runner can observe them, so the range and window checks run at the door.
/// The v1 argument spellings are not accepted.
#[test]
fn selected_lens_rejects_invalid_ranges_and_limits() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    for (tool, arguments) in [
        (
            "moot_lens_associations",
            args!["limit" => -1],
        ),
        (
            "moot_lens_concepts",
            args!["limit" => -1],
        ),
    ] {
        assert!(
            session.call(tool, &arguments).is_err(),
            "{tool} malformed public arguments must be an invalid-params fault"
        );
    }

    for (tool, arguments) in [
        (
            "moot_lens_moment",
            args!["windowStart" => "2027-01-02T00:00:00Z", "windowEnd" => "2027-01-01T00:00:00Z"],
        ),
        (
            "moot_lens_precedence",
            args![
                "windowStart" => "2027-01-02T00:00:00Z",
                "windowEnd" => "2027-01-01T00:00:00Z",
                "targetField" => "room",
                "targetValue" => "string:lens-live-room",
            ],
        ),
    ] {
        let refusal = session
            .call(tool, &arguments)
            .expect("a semantic window rejection is an operational refusal");
        assert_eq!(refusal["isError"], serde_json::json!(true), "{tool}: {refusal:?}");
        assert_eq!(refusal["structuredContent"]["error"]["code"], "lens_unavailable", "{tool}: {refusal:?}");
    }
}

/// `moot_lens_overlap` and `moot_lens_divergence` compare the selected estate
/// with a second estate the caller can read; the selected estate's own handle
/// UUID is refused exactly like an unregistered one.
#[test]
fn selected_comparison_lenses_refuse_the_estate_itself() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    // The comparison id is the handle UUID, not the registry key `estate_id`
    // (see comparison_lenses_refuse_the_serving_estate_with_peers_registered).
    let own_id = uuid::Uuid::from_bytes(session.default.handle.estate_uuid).hyphenated().to_string();
    for tool in ["moot_lens_overlap", "moot_lens_divergence"] {
        let result = session
            .call(tool, &args!["comparison_estate_id" => own_id.as_str()])
            .expect("a self comparison is an operational refusal, not a transport fault");
        assert_eq!(result["isError"], serde_json::json!(true), "{tool}: {result:?}");
        assert_eq!(result["structuredContent"]["error"]["code"], "lens_unavailable", "{tool}: {result:?}");
    }
}

// Swift twin: selectedLensUnknownEstateIsALensUnavailableRefusal in
// Tests/AriaMCPTests/AriaV2LensDispatchCoverageTests.swift.
#[test]
fn selected_lens_unknown_estate_is_a_lens_unavailable_refusal() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call(
        "moot_lens_keystones",
        &args![
            "wing" => "Agentic Memory",
            "estate_id" => "ffffffff-ffff-ffff-ffff-ffffffffffff",
        ],
    ).expect("unknown selected estate must render a public refusal");
    assert_eq!(result["isError"], serde_json::json!(true), "{result:?}");
    assert_eq!(
        result["structuredContent"]["error"],
        serde_json::json!({
            "code": "lens_unavailable",
            "message": "The requested estate is not available to this caller.",
            "retryable": false,
        }),
        "{result:?}"
    );
}
