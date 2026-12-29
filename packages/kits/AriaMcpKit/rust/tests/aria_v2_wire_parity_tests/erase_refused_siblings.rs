// codechi:test rit
use aria_mcp::{dispatcher::Dispatcher, estate_registry::EstateRegistry};
use locus_kit::{
    adjectives::Trust,
    drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor,
    frames::{CaptureFrame, MutationKind},
};
use serde_json::json;

use super::support::{call, data, file_api, is_success};

// ---------------------------------------------------------------------------
// A4 — refused_sibling_memory_ids must appear in erase JSON.
//
// The key is emitted unconditionally, matching the Swift port: [] on full
// erase, populated on partial erase.
// ---------------------------------------------------------------------------

#[test]
fn full_erase_emits_refused_sibling_ids_as_empty_array() {
    let registry = EstateRegistry::new_inmemory();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let id = file_api(&dispatcher, "Full-erase target — no siblings.", None);
    let result = call(&dispatcher, "moot_erase_memory", json!({
        "memory_id": id, "confirmation": true,
    }));
    assert!(is_success(&result), "full erase must not be isError; got: {result}");

    let d = data(&result);
    let refused = d["refused_sibling_memory_ids"].as_array()
        .unwrap_or_else(|| panic!(
            "refused_sibling_memory_ids must be present in full-erase JSON; got data = {d}"
        ));
    assert!(refused.is_empty(), "full erase must emit []; got: {:?}", refused);
}

#[test]
fn partial_erase_emits_refused_sibling_ids_with_refused_id() {
    let registry = EstateRegistry::new_inmemory();
    let now: i64 = 1_700_000_000_000;

    // Seed D1 (accepted) and D2 (active draft, same lineage) before Dispatcher
    // takes ownership of the registry.
    let (d1_id, d2_id) = {
        let coord = registry.coord.lock().expect("coord lock");

        let d1 = coord.capture(
            &registry.default.handle,
            CaptureFrame::new(
                "D1 — accepted sibling (refused on partial erase).",
                CaptureChannel::Typed, "wire-parity-tests",
                LatticeAnchor::udc("000"), "test", "test-model",
            ),
            now,
        ).expect("capture D1");

        coord.mutate_at(
            &registry.default.handle, &d1.id,
            MutationKind::CorrectTrust(Trust::Canonical), None, now,
        ).expect("correct trust");
        coord.mutate_at(
            &registry.default.handle, &d1.id,
            MutationKind::Accept, None, now,
        ).expect("accept D1");

        let mut d2_frame = CaptureFrame::new(
            "D2 — active draft, same lineage (erase target).",
            CaptureChannel::Typed, "wire-parity-tests",
            LatticeAnchor::udc("000"), "test", "test-model",
        );
        d2_frame.lineage_id = Some(d1.lineage_id);
        let d2 = coord.capture(&registry.default.handle, d2_frame, now + 100)
            .expect("capture D2");

        (d1.id, d2.id)
    };

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "test", "test-serial", None);

    let result = call(&dispatcher, "moot_erase_memory", json!({
        "memory_id": d2_id, "confirmation": true,
        "reason": "wire-parity-partial-erase-test",
    }));
    assert!(is_success(&result), "partial erase must not be isError; got: {result}");

    let d = data(&result);
    assert_eq!(
        d["outcome"].as_str().unwrap_or(""),
        "tombstoned_partially",
        "outcome must be tombstoned_partially; got: {:?}", d["outcome"]
    );

    let refused = d["refused_sibling_memory_ids"].as_array()
        .unwrap_or_else(|| panic!(
            "refused_sibling_memory_ids must be present in partial-erase JSON; got data = {d}"
        ));
    assert!(!refused.is_empty(), "refused list must be non-empty; got: {:?}", refused);
    assert!(
        refused.iter().any(|v| v.as_str().map_or(false, |s| s.to_lowercase() == d1_id.to_lowercase())),
        "refused list must contain D1 id ({d1_id}); got: {:?}", refused
    );
}
