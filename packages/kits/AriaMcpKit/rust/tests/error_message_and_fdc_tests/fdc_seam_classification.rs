// codechi:test rit
//! FDC classification of `moot_file_memory` content in the capture seam:
//! classifiable content, unclassifiable fallback, and reviewed computing aliases.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::filter::RecallFrame;

use crate::test_support::SelectedV2Session;

// ---------------------------------------------------------------------------
// One-door: FDC seam classifies moot_file_memory content
// ---------------------------------------------------------------------------

/// Filing a memory with classifiable content results in a drawer whose
/// `udc_code` is a real FDC code, not the "000" unclassified sentinel.
///
/// "Biology is the scientific study of life" reliably resolves to the FDC
/// natural-sciences region. Any non-"000" code confirms the seam's
/// Fdc::encode_anchor path ran. The test accesses the stored drawer via
/// the estate coordinator's `recall` method (the LocusKit read path) rather
/// than relying on the tool response text (which does not surface `udc_code`).
#[test]
fn file_memory_with_classifiable_content_sets_real_udc_code() {
    // _bare: controlled single-drawer estate — no seeded AI_Charter_Hint drawers,
    // so the "exactly one drawer" read-back targets this test's content.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    // File a memory whose content the FDC encoder reliably classifies.
    let classifiable = "Biology is the scientific study of life and living organisms, including their physical structure, chemical processes, molecular interactions, physiological mechanisms, and evolution.";
    let a = args![
        "content"  => classifiable,
        "subject"  => "Photosynthesis chemistry classifiable fixture.",
        "location" => "science-room"
    ];
    let result = session.call("moot_file_memory", &a).expect("file_memory must succeed");

    assert!(
        result["isError"] == serde_json::json!(false),
        "file_memory must succeed; got: {result:?}"
    );

    // Read back the drawer directly from the estate coordinator.
    // This exercises the stored `udc_code` field on the persisted Drawer.
    let coord = session.coord.lock().expect("coord lock must not be poisoned");
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time must be after UNIX epoch")
        .as_millis() as i64;

    let drawers = coord
        .recall(&session.default.handle, RecallFrame::new(vec![]), now)
        .expect("recall must succeed on a fresh estate");

    assert_eq!(drawers.len(), 1, "exactly one drawer must exist");

    let udc_code = &drawers[0].udc_code;
    // The unclassified sentinel is "000" (the UDC root). A classified drawer
    // must carry a more specific code resolved by the seam's Fdc::encode_anchor.
    assert!(
        udc_code != "000",
        "file_memory with classifiable content must set a real udc_code, not the '000' unclassified sentinel; got: '{udc_code}'"
    );
    assert!(
        !udc_code.is_empty(),
        "udc_code must not be empty after FDC classification"
    );
}

/// Filing a memory whose content is not classifiable (short noise text)
/// falls back gracefully without failing. Confirms the fallback path is live
/// and that FDC failure does not propagate as an error to the tool surface.
/// The assertion requires only a non-empty `udc_code`; both "000" and a
/// classified code are accepted.
#[test]
fn file_memory_with_unclassifiable_content_falls_back_to_root_code() {
    // _bare: controlled single-drawer estate — no seeded AI_Charter_Hint drawers,
    // so the "exactly one drawer" read-back targets this test's content.
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    // A string of random tokens with no meaningful FDC signature.
    let noise = "zzq xkj blrt fnp";
    let a = args![
        "content"  => noise,
        "subject"  => "Unclassifiable noise fixture.",
        "location" => "noise-room"
    ];
    let result = session
        .call("moot_file_memory", &a)
        .expect("file_memory must succeed even for unclassifiable content");

    assert!(
        result["isError"] == serde_json::json!(false),
        "file_memory must succeed even when FDC cannot classify; got: {result:?}"
    );

    // The drawer must exist (not error out).
    let coord = session.coord.lock().expect("coord lock must not be poisoned");
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time must be after UNIX epoch")
        .as_millis() as i64;

    let drawers = coord
        .recall(&session.default.handle, RecallFrame::new(vec![]), now)
        .expect("recall must succeed");

    assert_eq!(drawers.len(), 1, "exactly one drawer must exist");
    // The drawer may be "000" (sentinel) or a classified code — the important
    // thing is it exists and the code is non-empty.
    assert!(
        !drawers[0].udc_code.is_empty(),
        "udc_code must never be empty regardless of FDC outcome"
    );
}

// ---------------------------------------------------------------------------
// Honest-classification guard: no confidently-wrong specific codes for
// high-frequency cross-domain jargon.
// ---------------------------------------------------------------------------

/// Reviewed relative-index aliases must classify modern computing vocabulary
/// as computer science instead of allowing historical article terms to select
/// an unrelated code.
///
/// Both phrases resolve to 004 in the shared FDC conformance fixture; the
/// capture seam must preserve that result.
#[test]
fn reviewed_computing_aliases_survive_the_capture_seam() {
    let high_frequency_items = [
        ("computer software programming and information science", "cs-room"),
        ("internet network protocol server client communication system", "net-room"),
    ];

    for (content, location) in &high_frequency_items {
        // _bare: controlled single-drawer estate — no seeded AI_Charter_Hint
        // drawers, so the "one drawer per content item" read-back is exact.
        let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
        let subject: String = content.chars().take(120).collect();
        let a = args!["content" => *content, "subject" => subject.as_str(), "location" => *location];
        let result = session
            .call("moot_file_memory", &a)
            .expect("file_memory must succeed for high-frequency content");

        assert!(
            result["isError"] == serde_json::json!(false),
            "file_memory must succeed for high-frequency content '{content}'; got: {result:?}"
        );

        let coord = session.coord.lock().expect("coord lock");
        let now: i64 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time must be after UNIX epoch")
            .as_millis() as i64;
        let drawers = coord
            .recall(&session.default.handle, RecallFrame::new(vec![]), now)
            .expect("recall must succeed");

        assert_eq!(drawers.len(), 1, "one drawer per content item");

        let udc = &drawers[0].udc_code;
        assert_eq!(
            udc, "004",
            "reviewed computing aliases must survive capture; content='{content}'"
        );
    }
}
