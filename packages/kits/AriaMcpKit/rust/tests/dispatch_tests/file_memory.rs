// codechi:test rit
//! moot_file_memory: id and room, kind and sensitivity arguments, capture channel.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success};
use super::support::file_one_memory;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::{JSONRPCErrorCode, JsonValue};

// ---------------------------------------------------------------------------
// 4. Tier 1 — Core memory
// ---------------------------------------------------------------------------

#[test]
fn file_memory_returns_id_and_room() {
    let registry = EstateRegistry::new_inmemory_bare();
    let id = file_one_memory(&registry, "Sprint review notes Q2", "work/meetings");
    assert!(!id.is_empty(), "file_memory must return a non-empty id");
}

#[test]
fn file_memory_missing_content_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call("moot_file_memory", &args!["location" => "work"])
        .expect_err("missing content must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// kind and sensitivity must be decoded and applied to the CaptureFrame;
// otherwise they persist as the CaptureFrame defaults (Prose / Normal).

#[test]
fn file_memory_with_kind_code_persists_content_kind_code() {
    use locus_kit::drawer_operational::ContentKind;
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use aria_mcp::dispatch::wall_now;

    // _bare: no seeded wing/hint drawers — a controlled single-memory estate so
    // the read-back targets this test's drawer, not a seeded AI_Charter_Hint.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call(
        "moot_file_memory",
        &args![
            "content" => "fn main() { println!(\"hello\"); }",
        "subject" => "fn main() { println!(\"hello\"); }",
            "location" => "code/snippet",
            "kind" => "code"
        ],
    ).expect("file_memory with kind=code must succeed");
    assert!(is_success(&result), "file_memory kind=code must succeed; got: {result:?}");

    // Read back the filed drawer and assert contentKind == Code.
    let coord = session.coord.lock().unwrap();
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;
    frame.limit = Some(1);
    let drawers = coord
        .recall(&session.default.handle, frame, wall_now())
        .expect("recall must succeed");
    let drawer = drawers.first().expect("at least one drawer must be present");
    assert_eq!(
        drawer.content_kind(),
        ContentKind::Code,
        "kind=code must persist as ContentKind::Code; got {:?}",
        drawer.content_kind()
    );
}

#[test]
fn file_memory_with_sensitivity_restricted_persists_restricted() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use aria_mcp::dispatch::wall_now;

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call(
        "moot_file_memory",
        &args![
            "content" => "top-secret plan details",
        "subject" => "top-secret plan details",
            "location" => "vault/plans",
            "sensitivity" => "restricted"
        ],
    ).expect("file_memory with sensitivity=restricted must succeed");
    assert!(is_success(&result), "file_memory sensitivity=restricted must succeed; got: {result:?}");

    // Recall with an explicit sensitivity=Restricted filter. The default recall
    // ceiling is `SensitivityAtMost(Elevated)`, which would exclude Restricted
    // rows — the explicit filter overrides the default so the row is visible.
    let coord = session.coord.lock().unwrap();
    let mut frame = RecallFrame::new(vec![
        Filter::Sensitivity(AdjectiveSensitivity::Restricted),
    ]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;
    frame.limit = Some(1);
    let drawers = coord
        .recall(&session.default.handle, frame, wall_now())
        .expect("recall must succeed");
    let drawer = drawers.first().expect("at least one restricted drawer must be present");
    assert_eq!(
        drawer.adjective_sensitivity(),
        AdjectiveSensitivity::Restricted,
        "sensitivity=restricted must persist as AdjectiveSensitivity::Restricted; got {:?}",
        drawer.adjective_sensitivity()
    );
}

#[test]
fn file_memory_unknown_kind_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call(
        "moot_file_memory",
        &args![
            "content" => "some content",
        "subject" => "some content",
            "location" => "test/room",
            "kind" => "notAKind"
        ],
    ).expect_err("unknown kind must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

#[test]
fn file_memory_unknown_sensitivity_returns_invalid_params() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let err = session.call(
        "moot_file_memory",
        &args![
            "content" => "some content",
        "subject" => "some content",
            "location" => "test/room",
            "sensitivity" => "topSecret"
        ],
    ).expect_err("unknown sensitivity must produce transport fault");
    assert_eq!(err.code, JSONRPCErrorCode::INVALID_PARAMS);
}

// file_memory capture channel must be CaptureChannel::Actuator (cookbook §2.4:
// actuator-driven capture), not CaptureChannel::ImportedFile. The MCP surface
// is an AI actuator, not a file import.

#[test]
fn file_memory_sets_capture_channel_to_actuator() {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};
    use aria_mcp::dispatch::wall_now;

    // _bare: no seeded wing/hint drawers — a controlled single-memory estate so
    // the read-back targets this test's drawer, not a seeded AI_Charter_Hint.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call(
        "moot_file_memory",
        &args![
            "content" => "channel verification content",
        "subject" => "channel verification content",
            "location" => "channel/test"
        ],
    ).expect("file_memory must succeed");
    assert!(is_success(&result), "file_memory must succeed; got: {result:?}");

    let coord = session.coord.lock().unwrap();
    let mut frame = RecallFrame::new(vec![Filter::Unconfirmed]);
    frame.hydration_level = HydrationLevel::Full;
    frame.ordering = Ordering::ByEventTimeDesc;
    frame.limit = Some(1);
    let drawers = coord
        .recall(&session.default.handle, frame, wall_now())
        .expect("recall must succeed");
    let drawer = drawers.first().expect("at least one drawer must be present");
    assert_eq!(
        drawer.capture_channel(),
        CaptureChannel::Actuator,
        "file_memory must stamp CaptureChannel::Actuator (raw 5); got {:?}",
        drawer.capture_channel()
    );
}
