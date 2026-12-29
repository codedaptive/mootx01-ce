//! Fixtures for the contradiction tests, with five mounts: the unit tests in
//! aria_v2_contradictions_tests.rs use `binding` and `finding`; the unit tests in
//! surface_selection_tests.rs use everything else;
//! integration/file_memory_bench_clock_tests.rs uses `call` and `PROPOSE_PINNED_ISO`;
//! integration/surface_selection_tests.rs uses `call`;
//! the integration target (integration/contradictions/main.rs) uses all of them.

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JSONRPCRequest;
use aria_mcp::v2::contradictions::{V2ContradictionAnalysisBinding, V2ContradictionFinding};
use uuid::Uuid;
use std::sync::Arc;

// The surface_selection_tests mount does not use the analysis binding.
#[allow(dead_code)]
pub(crate) fn binding() -> V2ContradictionAnalysisBinding {
    V2ContradictionAnalysisBinding {
        estate_id: Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap(),
        authorization_context: "caller-1-policy-7".to_owned(),
        analysis_revision: "revision-1".to_owned(),
    }
}

// The surface_selection_tests mount does not use the finding.
#[allow(dead_code)]
pub(crate) fn finding() -> V2ContradictionFinding {
    V2ContradictionFinding {
        source_memory_id: "00000000-0000-0000-0000-000000000001".to_owned(),
        target_memory_id: "00000000-0000-0000-0000-000000000002".to_owned(),
        tier: 2,
        rule_or_cue_version: "negation_asymmetry@1".to_owned(),
        renewal_identity: "tier2:negation_asymmetry@1".to_owned(),
        source_digest: "source-digest".to_owned(),
        evidence_digest: "evidence-digest".to_owned(),
    }
}

// The aria_v2_contradictions_tests mount makes no tools calls.
#[allow(dead_code)]
pub(crate) fn call(dispatcher: &Dispatcher, name: &str, arguments: serde_json::Value) -> serde_json::Value {
    let request = JSONRPCRequest::decode(&serving_lib::JsonValue::try_from(serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })).unwrap())
    .expect("test request must decode");
    serde_json::from_slice::<serde_json::Value>(&dispatcher.handle(&request).encoded()).expect("response must serialize")
}

/// The pinned dispatch instant of the propose twins. Each twin dispatches its
/// hunt first, so the bench clock stamps the hunt with this instant and the
/// proposal one bench step (one second) later.
// The aria_v2_contradictions_tests mount does not use the pinned propose instant.
#[allow(dead_code)]
pub(crate) const PROPOSE_PINNED_ISO: &str = "2023-11-14T22:13:20.999Z";

/// Three claims that pairwise disagree on one opening time, so the hunt files
/// one candidate per pair. The contents are the Swift twin's, byte for byte.
const CONFLICTING_CLAIMS: [&str; 3] = [
    "Harbor office opening time is 08:00.",
    "Harbor office opening time is 09:00.",
    "Harbor office opening time is 10:00.",
];

/// The instant every claim's vector files at. The Swift twin files all three
/// vectors at `Date(timeIntervalSince1970: 1_700_000_000)`; `add_vector` takes
/// milliseconds, so that instant is 1_700_000_000_000.
const VECTOR_FILED_AT_MS: i64 = 1_700_000_000_000;

/// A bare in-memory estate holding `CONFLICTING_CLAIMS`. A vector store is
/// registered on it and each claim is embedded as a neighbour of the others, so
/// the lexical screen pairs them. Captures take fixed instants and the dispatch
/// clock is never read here.
// The aria_v2_contradictions_tests mount does not build a tools-call estate.
#[allow(dead_code)]
pub(crate) fn conflicting_claims_registry() -> EstateRegistry {
    use genius_locus_kit::WriteMode;
    use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
    use persistence_kit::{inmemory::InMemoryStorage, Storage};
    use substrate_types::fingerprint256::Fingerprint256;
    use synapsekit::vector_store::VectorStore;

    let registry = EstateRegistry::new_inmemory_bare();
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    vector_storage.open(&VectorStore::schema_declaration()).expect("vector schema must open");
    let vectors = Arc::new(VectorStore::new(vector_storage, None));
    let near = Fingerprint256::new(0, 0, 0, 0);
    {
        let mut coordinator = registry.coord.lock().expect("coordinator lock");
        coordinator.register_vector_store(&registry.default.handle, Arc::clone(&vectors));
        for (index, content) in CONFLICTING_CLAIMS.into_iter().enumerate() {
            let frame = CaptureFrame::new(
                content, CaptureChannel::Typed, "Qualification",
                LatticeAnchor::udc("004"), "propose-tests", "minilm-v6",
            );
            let filed_at = 1_700_000_000_000 + index as i64;
            let drawer = coordinator
                .capture_with_mode(&registry.default.handle, frame, filed_at, WriteMode::Impatient)
                .expect("claim capture must succeed");
            vectors.add_vector(&drawer.id, &near, "minilm-v6", "1.0", VECTOR_FILED_AT_MS).expect("claim vector must file");
        }
    }
    registry
}

/// Dispatches one hunt through `tools/call`, asserts it succeeds, and returns its `data`.
// The aria_v2_contradictions_tests mount does not hunt through tools calls.
#[allow(dead_code)]
pub(crate) fn hunt_through_tools_call(dispatcher: &Dispatcher) -> serde_json::Value {
    let hunt = call(dispatcher, "moot_hunt_contradictions", serde_json::json!({}));
    assert_eq!(hunt["result"]["isError"], false, "{hunt}");
    hunt["result"]["structuredContent"]["data"].clone()
}

/// The reference a hunt's `data` issued.
// The aria_v2_contradictions_tests mount does not read hunt references.
#[allow(dead_code)]
pub(crate) fn analysis_ref_of(hunt: &serde_json::Value) -> String {
    hunt["analysis_ref"].as_str().expect("hunt data carries its reference").to_owned()
}

/// The candidate IDs a hunt filed, in the hunt's own order. The three-claim
/// fixture must file at least two, or the twins have nothing to select.
// The aria_v2_contradictions_tests mount does not read hunt candidates.
#[allow(dead_code)]
pub(crate) fn hunt_candidate_ids(hunt: &serde_json::Value) -> Vec<String> {
    let ids: Vec<String> = hunt["candidates"]
        .as_array()
        .expect("hunt data carries candidates")
        .iter()
        .map(|candidate| candidate["candidate_id"].as_str().expect("candidate_id is a string").to_owned())
        .collect();
    assert!(ids.len() >= 2, "the three conflicting claims must file at least two candidates: {hunt}");
    ids
}

/// Dispatches one proposal through `tools/call` and asserts it succeeds. Returns
/// the whole response so callers can check `structuredContent` and its envelope.
// The aria_v2_contradictions_tests mount does not propose through tools calls.
#[allow(dead_code)]
pub(crate) fn propose_through_tools_call(dispatcher: &Dispatcher, analysis_ref: &str, requested: &[String]) -> serde_json::Value {
    let response = call(dispatcher, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": analysis_ref, "candidate_ids": requested,
    }));
    assert_eq!(response["result"]["isError"], false, "{response}");
    response
}

/// Each hunt candidate's id with the memory ids at its two ends.
// The aria_v2_contradictions_tests mount does not read hunt pairs.
#[allow(dead_code)]
pub(crate) fn candidate_pairs(hunt: &serde_json::Value) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    hunt["candidates"].as_array().expect("hunt data carries candidates").iter().map(|candidate| {
        let id = candidate["candidate_id"].as_str().expect("candidate_id is a string").to_owned();
        let ends = ["source", "target"].into_iter()
            .map(|end| candidate[end]["memory_id"].as_str().expect("endpoint memory id").to_lowercase())
            .collect();
        (id, ends)
    }).collect()
}

/// Every stored tunnel's lowercase id with the lowercase memory ids at its two
/// ends, read through the coordinator.
// The aria_v2_contradictions_tests mount does not read stored tunnels.
#[allow(dead_code)]
pub(crate) fn tunnel_endpoints(
    coordinator: &std::sync::Mutex<genius_locus_kit::coordinator::EstateCoordinator>,
    handle: &genius_locus_kit::handle::EstateHandle,
) -> std::collections::BTreeMap<String, std::collections::BTreeSet<String>> {
    coordinator.lock().expect("coordinator lock").all_tunnels(handle).expect("read tunnels").into_iter()
        .filter_map(|tunnel| {
            let ends = [tunnel.source_drawer_id?.to_lowercase(), tunnel.target_drawer_id?.to_lowercase()];
            Some((tunnel.id.to_lowercase(), ends.into_iter().collect()))
        })
        .collect()
}
