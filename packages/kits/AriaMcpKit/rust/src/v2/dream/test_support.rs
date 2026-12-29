//! Setup shared by the dream tests: a fixed cycle report, the fixed session
//! id, a fresh in-memory admission, and the session-id form check.
use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use uuid::Uuid;

use super::V2DreamAdmission;

pub(super) fn report_with_pairs(pairs: &[(&str, &str)]) -> neuron_kit::DreamingCycleReport {
    neuron_kit::DreamingCycleReport {
        candidates_considered: 7,
        proposals_emitted: Vec::new(),
        dreamed_tunnel_pairs: pairs.iter().map(|(source, target)| neuron_kit::DreamTunnelPair {
            source_drawer_id: (*source).to_owned(),
            target_drawer_id: (*target).to_owned(),
        }).collect(),
        suppressed_duplicates: 3,
        below_threshold: 1,
        candidate_scores: BTreeMap::new(),
        reward_by_target: BTreeMap::new(),
        diary_entry: neuron_kit::dreaming_cycle::DreamingDiaryEntry {
            agent_name: String::new(), entry: String::new(), topic: String::new(),
            wing: String::new(), room: String::new(),
        },
    }
}

/// The session id the test admissions carry. It has the v2 form that
/// `mint_session_id` produces, so a bracket marker written from it has the
/// same shape as one written from a minted id.
pub(super) const FIXED_SESSION_ID: &str = "0f1e2d3c-4b5a-4697-8877-665544332211";

pub(super) fn test_admission() -> V2DreamAdmission {
    let store: Arc<dyn locus_kit::drawer_store::DrawerStore> = Arc::new(
        locus_kit::drawer_store_inmemory::InMemoryDrawerStore::new(0, None).expect("store"),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open(store, locus_kit::estate_types::OwnerCredentials::new("owner"), 0, 100)
        .expect("open");
    V2DreamAdmission {
        estate_id: Uuid::nil(),
        estate_handle: handle,
        caller_binding: "caller".to_owned(),
        authorization_generation: "generation".to_owned(),
        now_millis: 1_700_000_000_000,
        session_id: FIXED_SESSION_ID.to_owned(),
    }
}

/// Asserts the v2 session-id form on `id`: 36 bytes, hyphens at offsets 8,
/// 13, 18 and 23, and lowercase hexadecimal at every other offset. This is a
/// byte walk rather than a regex, so the test adds no dependency.
pub(super) fn assert_session_id_form(id: &str) {
    assert_eq!(id.len(), 36, "a session id is 36 characters: {id:?}");
    for (offset, byte) in id.bytes().enumerate() {
        if matches!(offset, 8 | 13 | 18 | 23) {
            assert_eq!(byte, b'-', "offset {offset} must be a hyphen: {id:?}");
        } else {
            assert!(
                matches!(byte, b'0'..=b'9' | b'a'..=b'f'),
                "offset {offset} must be lowercase hexadecimal: {id:?}"
            );
        }
    }
}
