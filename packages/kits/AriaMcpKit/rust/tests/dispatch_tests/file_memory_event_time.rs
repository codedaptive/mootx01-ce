// codechi:test rit
//! moot_file_memory event_time argument: accepted, offset applied, invalid refused.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

/// file_memory with event_time ISO8601 string persists a back-dated
/// event_time. The selected-v2 decoder parses the event_time argument and
/// passes it as eventTime on the CaptureFrame.
#[test]
fn file_memory_with_event_time_is_accepted() {
    use aria_mcp::dispatch::wall_now;
    use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

    // _bare: no seeded wing/hint drawers — a controlled single-memory estate so
    // the read-back targets this test's drawer, not a seeded AI_Charter_Hint.
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    // File a memory with a back-dated event_time (2020-01-01T00:00:00Z).
    let result = session.call(
        "moot_file_memory",
        &args![
            "content" => "back-dated event content",
        "subject" => "back-dated event content",
            "location" => "temporal/test",
            "event_time" => "2020-01-01T00:00:00Z"
        ],
    )
    .expect("file_memory with event_time must succeed");
    assert!(
        is_success(&result),
        "file_memory with event_time must return success; got: {result:?}"
    );
    // Confirm the drawer was stored with the provided event_time (epoch ms
    // for 2020-01-01T00:00:00Z = 1577836800000, epoch-millisecond instants).
    let coord = session.coord.lock().unwrap();
    let drawers = coord
        .recall(
            &session.default.handle,
            RecallFrame {
                filter_chain: vec![Filter::CurrentlyBelieve],
                ordering: Ordering::ByEventTimeDesc,
                hydration_level: HydrationLevel::Full,
                limit: None,
                ..RecallFrame::new(vec![Filter::CurrentlyBelieve])
            },
            wall_now(),
        )
        .expect("recall must succeed");
    let drawer = drawers.first().expect("at least one drawer must exist");
    assert_eq!(
        drawer.event_time, 1_577_836_800_000_i64,
        "drawer event_time must be the back-dated epoch ms (2020-01-01T00:00:00Z); got: {}",
        drawer.event_time
    );
}

/// An offset instant is filed at the instant it names: 2020-01-01T05:00:00+05:00
/// is 2020-01-01T00:00:00Z.
#[test]
fn file_memory_event_time_offset_is_applied() {
    use aria_mcp::dispatch::wall_now;
    use locus_kit::filter::{Filter, RecallFrame};

    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let result = session.call(
        "moot_file_memory",
        &args![
            "content" => "offset event content",
            "subject" => "offset event content",
            "location" => "temporal/test",
            "event_time" => "2020-01-01T05:00:00+05:00"
        ],
    )
    .expect("file_memory with an offset event_time must succeed");
    assert!(is_success(&result), "got: {result:?}");
    let coord = session.coord.lock().unwrap();
    let drawers = coord
        .recall(&session.default.handle, RecallFrame::new(vec![Filter::CurrentlyBelieve]), wall_now())
        .expect("recall must succeed");
    let drawer = drawers.first().expect("the filed drawer");
    assert_eq!(drawer.event_time, 1_577_836_800_000_i64, "offset must be applied; got {}", drawer.event_time);
}

#[test]
fn file_memory_with_invalid_event_time_is_an_invalid_argument_without_write() {
    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let before = session.coord.lock().unwrap()
        .all_drawers(&session.default.handle).expect("baseline drawers").len();

    // The decoder refuses it as INVALID_PARAMS at `$.event_time`.
    let error = session.call(
        "moot_file_memory",
        &args![
            "content" => "must not be filed",
            "subject" => "must not be filed",
            "location" => "temporal/test",
            "event_time" => "not-an-instant"
        ],
    ).expect_err("malformed event_time must be refused at decode");
    assert_eq!(error.code, -32602);
    let data = error.data.expect("structured invalid argument");
    assert_eq!(data["path"], "$.event_time");
    assert_eq!(data["message"], "Argument 'event_time' must be an ISO-8601 instant.");

    let after = session.coord.lock().unwrap()
        .all_drawers(&session.default.handle).expect("post-refusal drawers").len();
    assert_eq!(after, before, "decoder refusal must occur before any write");
}
