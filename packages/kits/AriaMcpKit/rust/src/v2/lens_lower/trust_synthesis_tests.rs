// codechi:test rit
//! Tests of the trust-synthesis lens.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::filter::RecallFrame;

use crate::estate_registry::EstateRegistry;
use crate::v2::recall_lens::{
    V2RecallLensAdmission, V2RecallLensLower, V2RecallLensOperation, V2RecallLensRequest,
};

use super::{project_data, CoordinatorRecallLensLower};

/// Trust-synthesis keyInsights omits provenance-restricted rows (KEYINSIGHTS-PROV = a).
///
/// Scenario: two drawers. The admissible drawer has normal provenance
/// sensitivity (default raw 0); its first line must appear in keyInsights.
/// The restricted drawer is captured with `provenance_sensitivity:
/// Sensitivity::Restricted` (bits 30–35, raw 32); its canary first line
/// must NOT appear in keyInsights. Both ids must appear in ranked_ids.
///
/// Take-then-filter: max_count rows in stream order first, then drop
/// non-admissible rows from that slice. Filter-then-take would be wrong.
#[test]
fn trust_synthesis_key_insights_omits_provenance_restricted_rows() {
    use locus_kit::frames::CaptureFrame;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::provenance::Sensitivity;

    const NOW: i64 = 1_700_000_001_000_i64;
    const ADMISSIBLE_FIRST_LINE: &str = "PROV_B_ADMISSIBLE_LINE_for_keyInsights";
    const RESTRICTED_CANARY: &str = "PROV_B_RESTRICTED_CANARY_keyInsights_c3d1a7";

    // No charter seeding: the two test drawers must be the only rows so
    // keyInsights is not pre-filled by the charter hints that
    // `new_inmemory()` writes. Semantic recall lanes are still wired;
    // `EstateOpening::TRANSIENT` seeds no charters.
    let registry = EstateRegistry::new_inmemory_with(
        crate::estate_registry::EstateOpening::TRANSIENT,
    );
    let estate_handle = registry.default.handle.clone();

    let (admissible_id, restricted_id) = {
        let coord = registry.coord.lock().expect("coord lock");

        // Admissible drawer: normal provenance sensitivity (default raw 0).
        let admissible = coord.capture(
            &estate_handle,
            CaptureFrame::new(
                format!("{}\nSecond line of admissible content.", ADMISSIBLE_FIRST_LINE),
                CaptureChannel::Typed, "default",
                LatticeAnchor::udc("004"), "prov-b", "test-embed-v1",
            ),
            NOW,
        ).expect("capture admissible");

        // Restricted drawer: provenance_sensitivity = Restricted (bits 30–35 raw 32).
        // This is the provenance axis, NOT the adjective axis. Adjective restriction
        // (CorrectSensitivity) removes the row from recall entirely; provenance
        // restriction keeps the row in rankedIDs but gates its content from keyInsights.
        let mut restricted_frame = CaptureFrame::new(
            format!("{}\nSecond line of restricted content.", RESTRICTED_CANARY),
            CaptureChannel::Typed, "default",
            LatticeAnchor::udc("004"), "prov-b", "test-embed-v1",
        );
        restricted_frame.provenance_sensitivity = Sensitivity::Restricted;
        let restricted = coord.capture(
            &estate_handle,
            restricted_frame,
            NOW + 1,
        ).expect("capture restricted");

        (admissible.id, restricted.id)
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
        operation: V2RecallLensOperation::LensTrustSynthesis,
        estate_id: None,
        values: BTreeMap::new(),
    };

    let lower = CoordinatorRecallLensLower::new(Arc::clone(&registry.default.coord), Vec::new());
    let result = lower.execute(&admission, &request)
        .expect("trust synthesis execute");
    let data = project_data(&result).expect("project_data");

    // Retrieve keyInsights from context.
    let key_insights = data["context"]["keyInsights"]
        .as_array()
        .expect("keyInsights must be an array");
    let insight_strings: Vec<&str> = key_insights
        .iter()
        .filter_map(|v| v.as_str())
        .collect();

    // Restricted drawer's canary must not appear in keyInsights.
    assert!(
        !insight_strings.iter().any(|s| s.contains(RESTRICTED_CANARY)),
        "provenance-restricted canary must not appear in keyInsights: {:?}",
        insight_strings,
    );

    // Admissible drawer's first line must appear in keyInsights.
    assert!(
        insight_strings.iter().any(|s| s.contains(ADMISSIBLE_FIRST_LINE)),
        "admissible drawer first line must appear in keyInsights: {:?}",
        insight_strings,
    );

    // Both drawer ids must appear in rankedIDs (id is not body-derived content).
    // project_data maps ranked_ids → rankedIDs (camelCase wire key).
    let ranked_ids = data["rankedIDs"]
        .as_array()
        .expect("rankedIDs must be an array");
    let ranked_id_strs: Vec<&str> = ranked_ids
        .iter()
        .filter_map(|v| v["id"].as_str())
        .collect();
    assert!(
        ranked_id_strs.iter().any(|s| s.eq_ignore_ascii_case(&admissible_id)),
        "admissible drawer id must be present in rankedIDs: {:?}",
        ranked_id_strs,
    );
    assert!(
        ranked_id_strs.iter().any(|s| s.eq_ignore_ascii_case(&restricted_id)),
        "restricted drawer id must be present in rankedIDs (id is not body-derived content): {:?}",
        ranked_id_strs,
    );
}
