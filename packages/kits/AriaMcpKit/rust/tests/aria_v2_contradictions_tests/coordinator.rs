// codechi:test rit
use aria_mcp::v2::contradictions::{
    execute_coordinator_proposal, V2ContradictionAnalysisBinding, V2ContradictionAnalysisCache,
    V2ContradictionProposalRequest,
};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use super::contradictions_support::{binding, finding};

#[test]
fn propose_storage_fault_is_operation_failed() {
    let coordinator = Arc::new(Mutex::new(genius_locus_kit::coordinator::EstateCoordinator::new()));
    let handle = genius_locus_kit::handle::EstateHandle::new([1; 16], 0, 0).unwrap();
    let mut cache = V2ContradictionAnalysisCache::new();
    cache.store_hunt("analysis".into(), vec!["candidate".into()], binding(), vec![finding()], 100).unwrap();
    let request = V2ContradictionProposalRequest {
        analysis_ref: "analysis".into(), candidate_ids: vec!["candidate".into()], estate_id: None,
    };
    let refusal = execute_coordinator_proposal(&coordinator, &handle, &mut cache, &request, &binding(), 101).unwrap_err();
    assert_eq!(refusal.code, "operation_failed");
    assert!(!refusal.retryable);
    assert!(!refusal.message.is_empty());
    assert_ne!(refusal.message, "the contradiction analysis is stale; run the hunt again");
}

#[test]
fn v2_hunt_finds_older_contradiction_beyond_fifty_recent_probes() {
    let fixture_cue = substrate_ml::conflict_cue::evaluate(
        "North warehouse opening time is 08:00.",
        "North warehouse opening time is 09:00.");
    assert!(fixture_cue.kind.contradiction_tier().is_some(), "fixture has no supported lexical cue: {fixture_cue:?}");
    use genius_locus_kit::coordinator::EstateCoordinator;
    use locus_kit::{drawer_store_inmemory::InMemoryDrawerStore,
        estate_types::{OwnerCredentials, LatticeAnchor}, frames::CaptureFrame,
        drawer_operational::CaptureChannel};
    use persistence_kit::{Storage, inmemory::InMemoryStorage};
    use synapsekit::vector_store::VectorStore;
    use substrate_types::fingerprint256::Fingerprint256;
    let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    vector_storage.open(&VectorStore::schema_declaration()).unwrap();
    let vectors = Arc::new(VectorStore::new(vector_storage, None));
    coordinator.register_vector_store(&handle, vectors.clone());
    let near = Fingerprint256::new(0, 0, 0, 0);
    let far = Fingerprint256::new(u64::MAX, u64::MAX, u64::MAX, u64::MAX);
    let mut claim_ids = Vec::new();
    for index in 0..53 {
        let content = match index {
            0 => "North warehouse opening time is 08:00.",
            1 => "North warehouse opening time is 09:00.",
            _ => "Unrelated archive shelf inventory.",
        };
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "Qualification",
            LatticeAnchor::new("004", None, None, None), "test", "minilm-v6");
        let drawer = coordinator.capture(&handle, frame, 1_700_000_000_000 + index).unwrap();
        vectors.add_vector(&drawer.id, if index < 2 { &near } else { &far },
            "minilm-v6", "1.0", 1_700_000_000_000 + index).unwrap();
        if index < 2 { claim_ids.push(drawer.id); }
    }
    let legacy = coordinator.tiered_contradiction_search(&handle, None, 50, "minilm-v6", 50, 1_700_000_100_000).unwrap();
    assert!(legacy.tier1.is_empty() && legacy.tier2.is_empty() && legacy.tier3.is_empty(), "control must exclude the old pair");
    let context = V2ContradictionAnalysisBinding { estate_id: Uuid::from_bytes(handle.estate_uuid), ..binding() };
    let findings = aria_mcp::v2::contradictions::hunt_from_coordinator(&Arc::new(Mutex::new(coordinator)),
        &handle, &context, 1, 1_700_000_100_000).unwrap();
    assert_eq!(findings.len(), 1, "v2 must discover the older pair while honoring result limit");
    let actual: std::collections::BTreeSet<_> = [findings[0].source_memory_id.clone(), findings[0].target_memory_id.clone()].into_iter().collect();
    assert_eq!(actual, claim_ids.into_iter().collect());
}
