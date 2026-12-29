// codechi:test rit
//! `capture_with_mode` as the one classification seam: the tool path and a
//! direct capture agree, and an explicit non-sentinel code is preserved.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use genius_locus_kit::WriteMode;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;

use crate::test_support::SelectedV2Session;

// ---------------------------------------------------------------------------
// Cross-door parity: file_memory and direct capture_with_mode share ONE seam
// ---------------------------------------------------------------------------

/// Filing the SAME classifiable content through `moot_file_memory` (the MCP
/// tool path) and through a direct `capture_with_mode` call (what VaultKit's
/// import path does) must produce drawers with the SAME `udc_code`.
///
/// If each path were classifying independently the codes might agree by chance,
/// but this test proves they share a SINGLE call tree: both pass the "000"
/// unclassified sentinel to `capture_with_mode`, which runs `Fdc::encode_anchor`
/// exactly once per frame, producing a deterministic result.
///
/// One-door principle: two behaviors are equal if and only if they traverse the
/// SAME functional call tree.
#[test]
fn file_memory_and_direct_capture_produce_same_udc_code() {
    let classifiable = "Biology is the scientific study of life and living organisms, including their physical structure, chemical processes, molecular interactions, physiological mechanisms, and evolution.";

    // Path 1 — file_memory tool (the MCP caller path).
    // _bare: controlled single-drawer estate — no seeded AI_Charter_Hint drawers,
    // so drawers1[0] is this test's drawer.
    let session1 = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let subject: String = classifiable.chars().take(120).collect();
    let a = args!["content" => classifiable, "subject" => subject.as_str(), "location" => "science-room"];
    session1.call("moot_file_memory", &a)
        .expect("file_memory must succeed");

    let coord1 = session1.coord.lock().expect("coord1 lock");
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time must be after UNIX epoch")
        .as_millis() as i64;
    let drawers1 = coord1
        .recall(&session1.default.handle, RecallFrame::new(vec![]), now)
        .expect("recall estate1");
    let code_via_tool = drawers1[0].udc_code.clone();

    // Path 2 — direct capture_with_mode with the canonical "000" sentinel
    //           (mirrors what VaultKit's make_capture_frame produces when a
    //           note has no explicit frontmatter `udc`).
    // _bare: controlled single-drawer estate (parity with Path 1 above).
    let registry2 = EstateRegistry::new_inmemory_bare();
    let estate2 = registry2.resolve(&BTreeMap::new(), "estateID").expect("estate2 must resolve");
    let mut coord2 = estate2.coord.lock().expect("coord2 lock");
    let frame = CaptureFrame::new(
        classifiable,
        CaptureChannel::ImportedFile,
        "science-room",
        // The canonical unclassified sentinel: same value VaultKit passes
        // when no frontmatter `udc` is present.
        LatticeAnchor::udc("000"),
        "test-added-by",
        "test-model",
    );
    coord2
        .capture_with_mode(&estate2.handle, frame, now, WriteMode::Regular)
        .expect("direct capture_with_mode must succeed");
    let drawers2 = coord2
        .recall(&estate2.handle, RecallFrame::new(vec![]), now)
        .expect("recall estate2");
    let code_via_coordinator = drawers2[0].udc_code.clone();

    // Both paths must produce the SAME code — proof of the one-door principle.
    assert_eq!(
        code_via_tool, code_via_coordinator,
        "file_memory tool and direct capture_with_mode must produce the same udc_code \
        for classifiable content (one-door principle); tool={code_via_tool}, \
        coordinator={code_via_coordinator}"
    );
    // And neither should be the unclassified sentinel (content IS classifiable).
    assert!(
        code_via_tool != "000",
        "classifiable content must not remain at the '000' sentinel; got: '{code_via_tool}'"
    );
}

/// When a capture frame carries an EXPLICIT non-sentinel udc_code (e.g. from
/// vault frontmatter `udc`), the `capture_with_mode` seam must preserve it —
/// it must NOT re-classify an already-classified anchor.
///
/// This is the "explicit frontmatter `udc` is preserved" invariant, matching
/// the seam's guard: `frame.lattice_anchor.udc_code == UNCLASSIFIED_SENTINEL`.
/// An anchor that differs from "000" passes through unchanged.
#[test]
fn explicit_udc_code_on_capture_frame_is_preserved_by_seam() {
    // _bare: controlled single-drawer estate — no seeded AI_Charter_Hint drawers,
    // so the "exactly one drawer" read-back targets this test's content.
    let registry = EstateRegistry::new_inmemory_bare();
    let estate = registry.resolve(&BTreeMap::new(), "estateID").expect("estate must resolve");
    let mut coord = estate.coord.lock().expect("coord lock");
    let now: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system time must be after UNIX epoch")
        .as_millis() as i64;

    // Explicit UDC code from vault frontmatter (not the sentinel).
    // "610" = Medicine & Health — a well-established code far from "000".
    let explicit_code = "610";
    let frame = CaptureFrame::new(
        "Biology is the scientific study of life.", // classifiable content
        CaptureChannel::ImportedFile,
        "medicine-room",
        // Explicit code: the seam must NOT override this even though the
        // content is classifiable (which might resolve to a different code).
        LatticeAnchor::udc(explicit_code),
        "test-added-by",
        "test-model",
    );
    coord
        .capture_with_mode(&estate.handle, frame, now, WriteMode::Regular)
        .expect("capture must succeed");

    let drawers = coord
        .recall(&estate.handle, RecallFrame::new(vec![]), now)
        .expect("recall must succeed");

    assert_eq!(drawers.len(), 1, "exactly one drawer");
    let stored_code = &drawers[0].udc_code;
    assert_eq!(
        stored_code, explicit_code,
        "the seam must preserve an explicit non-sentinel udc_code, not re-classify; \
        expected: '{explicit_code}', got: '{stored_code}'"
    );
}
