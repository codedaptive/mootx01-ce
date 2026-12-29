// codechi:test rit
//! Unit tests that every rendered instant floors to its whole UTC second; the helpers
//! they use are in `support.rs`.

use crate::surface::*;
use super::support::{expect_instant, rendered};

/// Every rendered instant floors to its whole UTC second: `1700000000123`
/// renders `2023-11-14T22:13:20Z` and `-1` renders `1969-12-31T23:59:59Z`,
/// and no fraction is printed. Twin of Swift
/// `outputInstantsFloorToWholeUTCSeconds`; the vectors are shared in
/// `Tests/Conformance/aria_v2_output_instants.json`.
///
/// Covers the eight call sites of `epoch_millis_to_rfc3339`: canonical
/// `event_time` and `sourceContext.sourceTimestamp`; ordinary `event_time`,
/// `source_filed_at` and `source_event_time`; journal `written_at`; and the
/// hunt and proposal `expires_at`. The typed milliseconds are injected
/// directly, so this test does not exercise hydration of a stored Drawer
/// instant. The proposal runs at a later `now` than the hunt,
/// and its `expires_at` must still be the stamp the hunt cached.
#[test]
fn output_instants_floor_to_whole_utc_seconds() {
    use crate::v2::contradictions::{
        V2ContradictionAnalysisCache, V2ContradictionHuntRequest, V2ContradictionProposalRequest,
        ANALYSIS_REFERENCE_TTL_MS,
    };
    use crate::v2::knowledge_journal::{V2JournalEntry, V2KnowledgeFact, V2KnowledgeJournalResult};
    use crate::v2::operation::V2OperationEffect;
    use crate::v2::render::V2ResultMeta;
    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::estate_types::LatticeAnchor;
    use locus_kit::fact_query::{
        FactCoverage, FactQueryPage, FactQueryRecord, FactSourceContext, FactSourceState,
        KGFactCanonicalValue,
    };
    use locus_kit::frames::CaptureFrame;
    use locus_kit::kg_fact::KGFact;
    use locus_kit::kg_fact_operational::KGAssertionKind;
    use substrate_types::fingerprint256::Fingerprint256;

    let mut mismatches: Vec<String> = Vec::new();

    // The shared vectors, through the helper directly.
    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("../../../../Tests/Conformance/aria_v2_output_instants.json"))
            .expect("the output-instants fixture is JSON");
    for vector in fixture["vectors"].as_array().expect("vectors is an array") {
        let millis = vector["epoch_millis"].as_i64().expect("epoch_millis is an integer");
        let expected = vector["expected"].as_str().expect("expected is text");
        expect_instant(&mut mismatches, &format!("vector {millis}"), &epoch_millis_to_rfc3339(millis), expected);
    }

    // Canonical facts: event_time from filed_at, and sourceTimestamp.
    let canonical_value = KGFactCanonicalValue {
        catalog_id: "catalog".into(), catalog_digest: "digest".into(), shape_id: "work".into(),
        predicate_id: "works_at".into(), value_type: "text".into(), normalized_value: "Acme".into(),
        temporal_precision: None, assertion_kind: KGAssertionKind::Asserted,
        polarity: "positive".into(), modality: "factual".into(), attribution: None,
        payload_version: 3, source_attribution_proof: None, template_payload: None,
    };
    let page = FactQueryPage {
        facts: vec![FactQueryRecord {
            fact: KGFact::new(
                "00000000-0000-0000-0000-0000000000a1".into(), "Jane".into(), "works_at".into(), "Acme".into(),
                "00000000-0000-0000-0000-0000000000b1".into(), 1_700_000_000_123,
            ),
            canonical_value,
            source: FactSourceContext {
                source_id: "00000000-0000-0000-0000-0000000000b1".into(),
                source_revision: "rev-1".into(),
                current_state: FactSourceState::Current,
                visible_successor_ids: Vec::new(),
                source_timestamp: -1,
                evidence_available: true,
            },
        }],
        next_cursor: None,
        enumeration_complete: true,
        coverage: FactCoverage::default(),
        snapshot_revision: "snapshot-1".into(),
    };
    // The typed milliseconds the renderer reads, checked before the page moves.
    assert_eq!(
        (page.facts[0].fact.filed_at, page.facts[0].source.source_timestamp),
        (1_700_000_000_123, -1),
        "the typed milliseconds reach the renderer as given",
    );
    let canonical = knowledge_journal_data(V2KnowledgeJournalResult::CanonicalFacts(page));
    expect_instant(&mut mismatches, "canonical event_time",
        rendered(&canonical, "/facts/0/event_time"), "2023-11-14T22:13:20Z");
    expect_instant(&mut mismatches, "canonical sourceContext.sourceTimestamp",
        rendered(&canonical, "/facts/0/sourceContext/sourceTimestamp"), "1969-12-31T23:59:59Z");

    // Ordinary facts: event_time, and the optional source instants.
    let fact = V2KnowledgeFact {
        fact_id: uuid::Uuid::nil(), subject: "Jane".into(), predicate: "works_at".into(), object: "Acme".into(),
        source_memory_id: None, event_time_millis: 999, state: "active".into(), source_state: None,
        source_filed_at_millis: Some(-1_001), source_event_time_millis: Some(1_000),
        source_superseded_by: None, evidence_quote: None, canonical_value: None, provisional: false,
    };
    let ordinary = knowledge_journal_data(V2KnowledgeJournalResult::Fact(fact));
    expect_instant(&mut mismatches, "ordinary event_time",
        rendered(&ordinary, "/event_time"), "1970-01-01T00:00:00Z");
    expect_instant(&mut mismatches, "ordinary source_filed_at",
        rendered(&ordinary, "/source_filed_at"), "1969-12-31T23:59:58Z");
    expect_instant(&mut mismatches, "ordinary source_event_time",
        rendered(&ordinary, "/source_event_time"), "1970-01-01T00:00:01Z");

    // Journal entries: written_at.
    let entry = V2JournalEntry { agent_name: "test-agent".into(), entry: "note".into(), written_at_millis: -1 };
    let journal = knowledge_journal_data(V2KnowledgeJournalResult::JournalEntry(entry));
    expect_instant(&mut mismatches, "journal written_at",
        rendered(&journal, "/written_at"), "1969-12-31T23:59:59Z");

    // The contradiction flows. The cached stamp is hunt now plus the TTL, so
    // the hunt runs at the stamp minus the TTL, and the proposal runs a
    // second later. Both expires_at values must render the stamp.
    const CAPTURE_AT: i64 = 1_700_000_000_000;
    const EXPIRES_AT_MS: i64 = 1_700_000_600_999;
    let hunt_at = EXPIRES_AT_MS - ANALYSIS_REFERENCE_TTL_MS;
    let proposal_at = hunt_at + 1_000;

    // The default registry seeds the charter wings, and two charter drawers
    // contradict each other (a word-exclusion pair), so the hunt would return
    // them beside the pair under test. Charters are off here, so the hunt
    // returns exactly the pair this test files.
    let registry = crate::estate_registry::EstateRegistry::new_inmemory_with(
        crate::estate_registry::EstateOpening {
            federate: false,
            seed_charters: false,
            ..crate::estate_registry::EstateOpening::TRANSIENT
        },
    );
    let vectors = registry
        .coord
        .lock()
        .expect("coordinator lock")
        .vector_store_for(&registry.default.handle)
        .expect("the in-memory estate wires its vector store");
    let near = Fingerprint256::new(0, 0, 0, 0);
    let mut drawer_ids: Vec<String> = Vec::new();
    {
        let coord = registry.coord.lock().expect("coordinator lock");
        for content in ["North warehouse opening time is 08:00.", "North warehouse opening time is 09:00."] {
            let drawer = coord
                .capture(
                    &registry.default.handle,
                    CaptureFrame::new(content, CaptureChannel::Typed, "default",
                        LatticeAnchor::udc("000"), "test", "minilm-v6"),
                    CAPTURE_AT,
                )
                .expect("capture the contradicting memory");
            vectors.add_vector(&drawer.id, &near, "minilm-v6", "1.0", CAPTURE_AT).expect("embed the memory");
            drawer_ids.push(drawer.id.clone());
        }
    }

    let analyses = Arc::new(Mutex::new(V2ContradictionAnalysisCache::new()));
    let meta = V2ResultMeta::incomplete("test-build", "test-digest", V2OperationEffect::Read);
    let hunt = execute_contradiction_hunt(
        V2ContradictionHuntRequest { estate_id: None, limit: Some(10) },
        &serde_json::json!({"limit": 10}),
        &registry, &analyses, &meta, hunt_at,
    ).expect("the hunt renders");
    assert_eq!(hunt["isError"], false, "the hunt takes the candidates path: {hunt}");
    expect_instant(&mut mismatches, "hunt expires_at",
        rendered(&hunt, "/structuredContent/data/expires_at"), "2023-11-14T22:23:20Z");
    let candidates = hunt["structuredContent"]["data"]["candidates"].as_array().expect("the hunt lists its candidates");
    assert_eq!(candidates.len(), 1, "the hunt returns the one pair this test filed");
    let mut found = vec![
        candidates[0]["source"]["memory_id"].as_str().expect("source memory_id").to_owned(),
        candidates[0]["target"]["memory_id"].as_str().expect("target memory_id").to_owned(),
    ];
    found.sort();
    drawer_ids.sort();
    assert_eq!(found, drawer_ids, "the hunt pairs the two contradicting memories");
    let analysis_ref = hunt["structuredContent"]["data"]["analysis_ref"].as_str().expect("analysis_ref").to_owned();
    let candidate_id = candidates[0]["candidate_id"].as_str().expect("candidate_id").to_owned();
    assert_eq!(
        analyses.lock().expect("analysis cache lock").expires_at_ms(&analysis_ref, hunt_at),
        Some(EXPIRES_AT_MS),
        "the cache stamps the hunt's now plus the TTL",
    );

    let proposal = execute_contradiction_proposal(
        V2ContradictionProposalRequest {
            analysis_ref: analysis_ref.clone(),
            candidate_ids: vec![candidate_id.clone()],
            estate_id: None,
        },
        &serde_json::json!({"analysis_ref": analysis_ref, "candidate_ids": [candidate_id]}),
        &registry, &analyses, &meta, proposal_at,
    ).expect("the proposal renders");
    assert_eq!(proposal["isError"], false, "the proposal takes the candidates path: {proposal}");
    expect_instant(&mut mismatches, "proposal expires_at (cached stamp)",
        rendered(&proposal, "/structuredContent/data/expires_at"), "2023-11-14T22:23:20Z");
    assert!(proposal["structuredContent"]["data"]["candidates"][0].get("candidate_id").is_none());
    assert!(proposal["structuredContent"]["data"].get("analysis_ref").is_none());
    assert_eq!(proposal["structuredContent"]["data"]["candidates"][0]["status"], "created",
        "the first filing creates the tunnel: {proposal}");

    assert!(mismatches.is_empty(), "whole-second instants do not floor:\n{}", mismatches.join("\n"));
}
