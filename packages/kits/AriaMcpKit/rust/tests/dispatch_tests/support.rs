//! Helpers shared by the dispatch-test pieces: result readers and memory seeders.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// Test helpers
// ---------------------------------------------------------------------------

pub(super) fn content_text(result: &serde_json::Value) -> &str {
    result["content"][0]["text"].as_str().unwrap_or("")
}

pub(super) fn is_tool_error(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(true)
}

/// Seed content directly into any estate by calling `coord.capture`, bypassing
/// the MCP direct-routing gate (which is restricted to the default estate).
/// Used by federation tests to populate non-default source estates without
/// going through `moot_file_memory`.
pub(super) fn seed_in_source(
    registry: &EstateRegistry,
    source_handle: &genius_locus_kit::EstateHandle,
    content: &str,
    room: &str,
) {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        room,
        LatticeAnchor::udc("004"),
        "aria-mcp-tests",
        "default",
    );
    // Subject carries the capped content: dense-row replies show subjects, never content.
    frame.subject = Some(content.chars().take(120).collect());
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(source_handle, frame, now)
        .expect("seed_in_source capture must succeed");
}

/// File a memory into the default estate and return its id.
pub(super) fn file_one_memory(registry: &EstateRegistry, content: &str, location: &str) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    // Capture through the live coordinator seam so fixture setup never
    // re-enters the dispatch wire. `capture` is synchronous, so the memory
    // exists before the next public operation runs.
    let subject: String = content.chars().take(120).collect();
    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        location,
        LatticeAnchor::udc("004"),
        "aria-mcp-tests",
        "default",
    );
    frame.subject = Some(subject);
    let coord = registry.coord.lock().unwrap();
    coord
        .capture(&registry.default.handle, frame, aria_mcp::dispatch::wall_now())
        .expect("fixture capture must succeed")
        .id
}

/// Selected-v2 counterpart for fixtures that need their writes and reads to
/// share one dispatcher-owned session.
pub(super) fn file_one_memory_v2(session: &SelectedV2Session, content: &str, location: &str) -> String {
    let subject: String = content.chars().take(120).collect();
    let result = session
        .call(
            "moot_file_memory",
            &args![
                "content" => content,
                "subject" => subject.as_str(),
                "location" => location,
                "impatient" => true
            ],
        )
        .expect("selected-v2 file_memory must succeed");
    assert!(is_success(&result), "file_memory should succeed; got: {result:?}");
    selected_data(&result)["memory_id"]
        .as_str()
        .expect("file_memory must return structured memory_id")
        .to_owned()
}

pub(super) fn file_one_memory_v2_with_exportability(
    session: &SelectedV2Session,
    content: &str,
    location: &str,
    exportability: Option<&str>,
) -> String {
    let subject: String = content.chars().take(120).collect();
    let mut arguments = args![
        "content" => content,
        "subject" => subject.as_str(),
        "location" => location,
        "impatient" => true
    ];
    if let Some(exportability) = exportability {
        arguments.insert(
            "exportability".to_owned(),
            JsonValue::String(exportability.to_owned()),
        );
    }
    let result = session
        .call("moot_file_memory", &arguments)
        .expect("selected-v2 file_memory must succeed");
    assert!(is_success(&result), "file_memory should succeed; got: {result:?}");
    selected_data(&result)["memory_id"]
        .as_str()
        .expect("file_memory must return structured memory_id")
        .to_owned()
}

pub(super) fn selected_result_ids(result: &serde_json::Value) -> Vec<&str> {
    selected_data(result)["results"]
        .as_array()
        .expect("selected-v2 recall must return results array")
        .iter()
        .filter_map(|row| row["id"].as_str())
        .collect()
}

pub(super) fn file_one_memory_with_provenance_sensitivity(
    registry: &EstateRegistry,
    content: &str,
    location: &str,
    sensitivity: locus_kit::provenance::Sensitivity,
) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        location,
        LatticeAnchor::udc("004"),
        "aria-mcp-tests",
        "default",
    );
    frame.provenance_sensitivity = sensitivity;

    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    let drawer = coord
        .capture(&registry.default.handle, frame, now)
        .expect("provenance-sensitive capture must succeed");
    drawer.id.clone()
}

pub(super) fn seed_code_memory_with_anchor(
    registry: &EstateRegistry,
    content: &str,
    code: &str,
) -> String {
    use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let mut frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "fdc-reclassify",
        LatticeAnchor::new(code, None, None, None),
        "aria-mcp-tests",
        "default",
    );
    frame.kind = ContentKind::Code;
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    coord.capture(&registry.default.handle, frame, now)
        .expect("seed code capture must succeed").id
}

/// Fixture: seed a drawer whose
/// anchor carries populated `udcFacets` / `wikidataQidsSecondary`, so the
/// reclassify-apply test can assert the repair carries them forward
/// unchanged rather than defaulting them to `None`.
pub(super) fn seed_memory_with_full_anchor(
    registry: &EstateRegistry,
    content: &str,
    code: &str,
    qid: Option<&str>,
    facets: Option<&str>,
    secondary_qids: Option<&str>,
) -> String {
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::frames::CaptureFrame;

    let frame = CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "fdc-reclassify",
        LatticeAnchor::new(
            code,
            facets.map(ToOwned::to_owned),
            qid.map(ToOwned::to_owned),
            secondary_qids.map(ToOwned::to_owned),
        ),
        "aria-mcp-tests",
        "default",
    );
    let now = aria_mcp::dispatch::wall_now();
    let coord = registry.coord.lock().unwrap();
    let drawer = coord
        .capture(&registry.default.handle, frame, now)
        .expect("seed_memory_with_full_anchor capture must succeed");
    drawer.id
}
