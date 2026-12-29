// codechi:test rit
//! Tests of the contradiction lens and its projection.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::filter::RecallFrame;

use crate::estate_registry::EstateRegistry;
use crate::v2::recall_lens::{
    V2RecallLensAdmission, V2RecallLensLower, V2RecallLensOperation, V2RecallLensRequest,
};
use serving_lib::JsonValue;

use super::{project_data, result, row, CoordinatorRecallLensLower};

#[test]
fn contradiction_lower_reads_the_selected_estate_without_a_v1_runner() {
    let registry = EstateRegistry::new_inmemory();
    let estate_handle = registry.default.handle.clone();
    let admission = V2RecallLensAdmission {
        estate_id: uuid::Uuid::from_bytes(estate_handle.estate_uuid),
        estate_handle,
        caller_binding: "test-caller".to_owned(),
        authorization_generation: "test-generation".to_owned(),
        authorization_frame: RecallFrame::new(vec![]),
        now_millis: 1_700_000_000_000,
    };
    let request = V2RecallLensRequest {
        operation: V2RecallLensOperation::LensContradiction,
        estate_id: None,
        values: BTreeMap::new(),
    };

    let lower = CoordinatorRecallLensLower::new(Arc::clone(&registry.default.coord), Vec::new());
    let result = lower.execute(&admission, &request).expect("empty selected estate");

    assert_eq!(
        project_data(&result),
        Ok(serde_json::json!({
            "contradictsTunnels": [],
            "conflictingFacts": [],
            // An empty estate reports zero of everything, INCLUDING the
            // withheld counts, so "none" is stated rather than inferred.
            "totalContradictionCount": 0,
            "totalConflictingFactGroupCount": 0,
            "withheldContradictionCount": 0,
            "withheldConflictingFactGroupCount": 0,
        }))
    );
}

/// A contradiction tunnel keeps its endpoint ids even when one endpoint
/// was later restricted (stale edge). WITHHELD-ID-ONLY: an id
/// is not body-derived content, so it is always emitted for kept tunnels.
///
/// Asserted at the wire layer (camelCase keys via `project_data`).
#[test]
fn contradiction_lens_emits_restricted_stale_edge_endpoint_id() {
    use locus_kit::frames::{CaptureFrame, TunnelCaptureFrame, MutationKind};
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::tunnel_operational::TunnelKind;
    use locus_kit::adjectives::AdjectiveSensitivity;

    const NOW: i64 = 1_700_000_000_000_i64;
    const CANARY: &str = "PROV_B_STALE_EDGE_CANARY_40ef72a1";

    let registry = EstateRegistry::new_inmemory();
    let estate_handle = registry.default.handle.clone();

    let (source_id, target_id) = {
        let coord = registry.coord.lock().expect("coord lock");

        // Both drawers Normal at capture: tunnel inherits Normal bitmap.
        let source = coord.capture(
            &estate_handle,
            CaptureFrame::new(
                "prov-b source content",
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("004"), "prov-b", "test-embed-v1",
            ),
            NOW,
        ).expect("capture source");

        let target = coord.capture(
            &estate_handle,
            {
                let mut f = CaptureFrame::new(
                    format!("prov-b target content {}", CANARY),
                    CaptureChannel::Typed, "default",
                    LatticeAnchor::udc("004"), "prov-b", "test-embed-v1",
                );
                f.subject = Some(format!("{} prov-b target subject", CANARY));
                f
            },
            NOW + 1,
        ).expect("capture target");

        // Capture a .Contradicts tunnel while both endpoints are Normal.
        let estate = coord.estate_for(&estate_handle).expect("estate_for");
        let mut frame = TunnelCaptureFrame::new(
            "study", "r", "study", "r", "contradicts", "prov-b",
        );
        frame.source_drawer_id = Some(source.id.clone());
        frame.target_drawer_id = Some(target.id.clone());
        frame.kind = TunnelKind::Contradicts;
        estate.capture_tunnel(frame, NOW + 2).expect("capture tunnel");

        // Stale edge: raise target to Restricted after the tunnel exists.
        // The tunnel's adjective bitmap is not updated by CorrectSensitivity.
        coord.mutate_at(
            &estate_handle, &target.id,
            MutationKind::CorrectSensitivity(AdjectiveSensitivity::Restricted), None, NOW + 3,
        ).expect("raise target to Restricted");

        (source.id, target.id)
    };

    let admission = V2RecallLensAdmission {
        estate_id: uuid::Uuid::from_bytes(estate_handle.estate_uuid),
        estate_handle,
        caller_binding: "test-caller".to_owned(),
        authorization_generation: "test-generation".to_owned(),
        authorization_frame: RecallFrame::new(vec![]),
        now_millis: NOW,
    };
    let request = V2RecallLensRequest {
        operation: V2RecallLensOperation::LensContradiction,
        estate_id: None,
        values: BTreeMap::new(),
    };

    let lower = CoordinatorRecallLensLower::new(Arc::clone(&registry.default.coord), Vec::new());
    let result = lower.execute(&admission, &request).expect("contradiction lens execute");
    let data = project_data(&result).expect("project_data");

    // The tunnel must be present.
    let tunnels = data["contradictsTunnels"].as_array().expect("contradictsTunnels array");
    assert_eq!(tunnels.len(), 1, "one contradiction tunnel must be present");

    let row = &tunnels[0];
    // Both endpoint ids must appear regardless of the target's restriction.
    assert_eq!(
        row["sourceDrawerId"].as_str(), Some(source_id.as_str()),
        "sourceDrawerId must be emitted"
    );
    assert_eq!(
        row["targetDrawerId"].as_str(), Some(target_id.as_str()),
        "targetDrawerId must be emitted even for the restricted endpoint (WITHHELD-ID-ONLY = a)"
    );

    // The row may carry only id, lifecycle, sourceDrawerId, targetDrawerId.
    let row_obj = row.as_object().expect("row is an object");
    for key in row_obj.keys() {
        assert!(
            matches!(key.as_str(), "id" | "lifecycle" | "sourceDrawerId" | "targetDrawerId"),
            "unexpected key in tunnel row: {key}"
        );
    }

    // Canary from the restricted endpoint must not bleed into the response.
    let serialized = data.to_string();
    assert!(
        !serialized.contains(CANARY),
        "canary from restricted endpoint must not appear in the lens output"
    );

    // withheldContradictionCount is 0: the tunnel bitmap is Normal.
    assert_eq!(
        data["withheldContradictionCount"], 0,
        "the tunnel is Normal; the endpoint restriction does not withhold it"
    );
}

#[test]
fn contradiction_projection_uses_the_frozen_camel_case_schema_without_text() {
    let result = result(
        V2RecallLensOperation::LensContradiction,
        vec![row([
            (
                "contradicts_tunnels",
                JsonValue::Array(vec![JsonValue::Object(row([
                    ("id", JsonValue::String("tunnel-1".to_owned())),
                    ("source_drawer_id", JsonValue::String("memory-a".to_owned())),
                    ("target_drawer_id", JsonValue::String("memory-b".to_owned())),
                    ("lifecycle", JsonValue::String("proposed".to_owned())),
                ]))]),
            ),
            (
                "conflicting_facts",
                JsonValue::Array(vec![JsonValue::Object(row([
                    ("subject", JsonValue::String("project".to_owned())),
                    ("predicate", JsonValue::String("status".to_owned())),
                    (
                        "objects",
                        JsonValue::Array(vec![
                            JsonValue::String("green".to_owned()),
                            JsonValue::String("red".to_owned()),
                        ]),
                    ),
                ]))]),
            ),
            // The tallies travel with the row: the projection requires
            // them, because a payload without them cannot say whether a
            // contradiction was withheld.
            ("total_contradiction_count", JsonValue::Integer(1)),
            ("total_conflicting_fact_group_count", JsonValue::Integer(1)),
            ("withheld_contradiction_count", JsonValue::Integer(0)),
            ("withheld_conflicting_fact_group_count", JsonValue::Integer(0)),
        ])],
    );

    assert_eq!(
        project_data(&result),
        Ok(serde_json::json!({
            "contradictsTunnels": [{
                "id": "tunnel-1",
                "sourceDrawerId": "memory-a",
                "targetDrawerId": "memory-b",
                "lifecycle": "proposed",
            }],
            "conflictingFacts": [{
                "subject": "project",
                "predicate": "status",
                "objects": ["green", "red"],
            }],
            // Both rows are visible in this fixture, so the totals match
            // the emitted rows and nothing is withheld.
            "totalContradictionCount": 1,
            "totalConflictingFactGroupCount": 1,
            "withheldContradictionCount": 0,
            "withheldConflictingFactGroupCount": 0,
        }))
    );
}
