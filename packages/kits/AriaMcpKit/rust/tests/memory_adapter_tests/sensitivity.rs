// codechi:test rit
//! Sensitivity tiers through the selected-v2 dispatcher: hidden tiers and elevated-tier preservation on edit.

use std::collections::BTreeMap;
use serving_lib::JsonValue;
use aria_mcp::{dispatch::wall_now, estate_registry::EstateRegistry};
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::CaptureFrame,
};
use crate::test_support::SelectedV2Session;

use super::support::{is_error, text};

/// Seed through the session's pre-captured test observation handles before
/// exercising the same session's dispatcher-owned state.
fn seed_memory_file_session(
    session: &SelectedV2Session,
    room: &str,
    content: &str,
    sensitivity: AdjectiveSensitivity,
) {
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Actuator,
        room,
        LatticeAnchor::udc("000"),
        "aria-mcp-tests",
        "default",
    );
    frame.wing = Some("memories".to_string());
    frame.sensitivity = sensitivity;
    let coord = session.coord.lock().unwrap();
    coord
        .capture(&session.default.handle, frame, wall_now())
        .expect("seed_memory_file: capture must succeed");
}

// ---------------------------------------------------------------------------
// Sensitivity tiers through the selected-v2 dispatcher
// ---------------------------------------------------------------------------

/// Dispatch one `memory` call through the test-local memory-enabled session.
fn memory_with_session(
    a: &BTreeMap<String, JsonValue>,
    session: &SelectedV2Session,
) -> serde_json::Value {
    session.call("memory", a).expect("memory dispatch must not throw")
}

/// The adjective sensitivity of the live drawer in the `memories` wing whose
/// content contains `marker`, read through an explicit sensitivity filter so
/// a restricted or secret row is visible to the assertion.
fn filed_tier_of_session(
    session: &SelectedV2Session,
    marker: &str,
    tier: AdjectiveSensitivity,
) -> Option<AdjectiveSensitivity> {
    use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
    let coord = session.coord.lock().unwrap();
    let mut frame = RecallFrame::new(vec![Filter::Sensitivity(tier)]);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(50);
    coord
        .recall(&session.default.handle, frame, wall_now())
        .expect("recall must succeed")
        .into_iter()
        .find(|d| d.tombstoned_at.is_none() && d.content.contains(marker))
        .map(|d| d.adjective_sensitivity())
}

/// The public `memory` tool has an elevated-or-below read ceiling without a
/// grant. Restricted and secret drawers must be indistinguishable from absent
/// paths while the normal and elevated controls remain visible.
#[test]
fn memory_tool_excludes_hidden_tiers_through_selected_dispatcher() {
    let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare());
    seed_memory_file_session(&session, "normal.txt", "visible normal", AdjectiveSensitivity::Normal);
    seed_memory_file_session(&session, "elevated.txt", "visible elevated", AdjectiveSensitivity::Elevated);
    seed_memory_file_session(&session, "private.txt", "private restricted secret-value", AdjectiveSensitivity::Restricted);
    seed_memory_file_session(&session, "secret.txt", "top secret secret-value", AdjectiveSensitivity::Secret);

    let listing = memory_with_session(&args!["command" => "view", "path" => "/memories"], &session);
    let listing_text = text(&listing);
    assert!(!is_error(&listing), "memory root view must succeed: {listing_text}");
    assert!(listing_text.contains("/memories/normal.txt"), "{listing_text}");
    assert!(listing_text.contains("/memories/elevated.txt"), "{listing_text}");
    assert!(!listing_text.contains("/memories/private.txt"), "{listing_text}");
    assert!(!listing_text.contains("/memories/secret.txt"), "{listing_text}");

    let private_view = memory_with_session(
        &args!["command" => "view", "path" => "/memories/private.txt"],
        &session,
    );
    let private_text = text(&private_view);
    assert!(is_error(&private_view), "hidden path must use the ordinary missing refusal (isError true): {private_text}");
    assert!(private_text.contains("does not exist"), "{private_text}");
    assert!(!private_text.contains("private restricted secret-value"), "{private_text}");
}

/// Editing an elevated drawer through the public dispatcher must retain the
/// source tier; it must not silently downgrade the new drawer to normal.
#[test]
fn memory_tool_edit_preserves_elevated_sensitivity_through_selected_dispatcher() {
    let session = SelectedV2Session::new_with_memory_enabled(EstateRegistry::new_inmemory_bare());
    seed_memory_file_session(&session, "elevated.txt", "elevated old text", AdjectiveSensitivity::Elevated);

    let edit = memory_with_session(
        &args![
            "command" => "str_replace",
            "path" => "/memories/elevated.txt",
            "old_str" => "old",
            "new_str" => "new",
        ],
        &session,
    );
    assert!(!is_error(&edit), "elevated edit must succeed: {}", text(&edit));
    assert!(text(&edit).contains("edited"), "{}", text(&edit));
    assert_eq!(
        filed_tier_of_session(&session, "elevated new text", AdjectiveSensitivity::Elevated),
        Some(AdjectiveSensitivity::Elevated),
        "str_replace re-capture must carry the source tier rather than downgrade to normal",
    );
}
