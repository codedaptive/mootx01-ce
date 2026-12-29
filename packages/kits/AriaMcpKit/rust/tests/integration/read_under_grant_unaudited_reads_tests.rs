// codechi:test rit
//! Grant-protected read paths share a real estate and faulting audit storage.
use std::{collections::BTreeMap, sync::Arc};
use corpus_kit::encoder::{CrossEncoderProfile, EncoderError, EncoderModelSpec, PairScorer, SpanEncoder};
use genius_locus_kit::{coordinator::EstateCoordinator, span_rerank::{encoder_spec_from_row, SpanEncoderQuerySeam, SynapseSpanVectorReader}};
use locus_kit::{drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
use synapsekit::vector_store::{SpanVectorInput, VectorStore};
use persistence_kit::inmemory::InMemoryStorage;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::audit::{EntryUUID, UnifiedAuditVerb};
use locus_kit::adjectives::AdjectiveSensitivity;
use persistence_kit::{Column, StoragePredicate, types::TypedValue};
use serde_json::json;
use uuid::Uuid;

use crate::first_party_call_support::{args, filed_memory};
use crate::test_support::SelectedV2Session;

use super::read_under_grant_failing_storage::{fixture_session, arm_grant, endpoint_fixture, assert_endpoint_audits};

const FIXTURE_NOW: i64 = 1_780_000_000_000;

struct UniformSpanEncoder(EncoderModelSpec);
impl SpanEncoder for UniformSpanEncoder {
    fn spec(&self) -> &EncoderModelSpec { &self.0 }
    fn encode_query(&self, _: &str) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0 / 384_f32.sqrt(); 384]) }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, EncoderError> {
        Ok(spans.iter().map(|_| vec![1.0 / 384_f32.sqrt(); 384]).collect())
    }
}
struct UniformPairScorer(CrossEncoderProfile);
impl PairScorer for UniformPairScorer {
    fn profile(&self) -> &CrossEncoderProfile { &self.0 }
    fn backend(&self) -> &str { "grant-test" }
    fn score(&self, _: &str, spans: &[&str]) -> Result<Vec<f32>, EncoderError> { Ok(vec![1.0; spans.len()]) }
}

pub(super) fn seed_three(session: &SelectedV2Session, code: &str) -> [String; 3] {
    let coord = session.coord.lock().unwrap();
    ["alpha", "beta", "gamma"].map(|label| {
        let content = if code == "362.4" {
            format!("```bash\nread_signal && git status --short # {label}\n```")
        } else {
            format!("User: the kettle was descaled on sunday {label}\nAssistant: noted the kettle descaling for the kitchen log {label}")
        };
        let frame = CaptureFrame::new(content, CaptureChannel::Typed, "grant-test",
            LatticeAnchor::new(code, None, Some("Q12131".to_owned()), None), "grant-test", "test");
        coord.capture(&session.default.handle, frame, FIXTURE_NOW).unwrap().id
    })
}

pub(super) fn assert_served(reply: &serde_json::Value, a: &str, b: &str, c: &str) {
    assert_eq!(reply["isError"], false, "{reply}");
    let body = reply.to_string().to_lowercase();
    assert!(!body.contains(&a.to_lowercase()), "{reply}");
    assert!(body.contains(&b.to_lowercase()), "{reply}");
    assert!(body.contains(&c.to_lowercase()), "{reply}");
}

#[test]
fn transcript_recall_omits_drawer_whose_audit_fails() {
    let (session, storage, failed) = fixture_session();
    let [a, b, c] = seed_three(&session, "0");
    {
        let mut coord = session.coord.lock().unwrap();
        let handle = &session.default.handle;
        let corpus = crate::attached_corpus_support::attached_corpus(&coord, handle,
            Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
        for id in [&a, &b, &c] { corpus.index_content(id, FIXTURE_NOW).unwrap(); }
        coord.register_corpus(handle, corpus).unwrap();
        let vectors = Arc::new(VectorStore::open(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()))).unwrap());
        let record = EstateCoordinator::default_encoder_model_row(true);
        let encoder: Arc<dyn SpanEncoder> = Arc::new(UniformSpanEncoder(encoder_spec_from_row(&record)));
        coord.seed_default_encoder_model_if_absent(handle).unwrap();
        coord.register_span_encoder(handle, encoder.clone());
        coord.register_span_rerank(handle, Arc::new(SpanEncoderQuerySeam(encoder)), Arc::new(SynapseSpanVectorReader(vectors.clone())), 30);
        coord.register_pair_scorer(handle, Arc::new(UniformPairScorer(CrossEncoderProfile::minilm_l6())));
        for id in [&a, &b, &c] {
            let drawer = session.default.store.get_drawer(id).unwrap().unwrap();
            vectors.write_span_vectors(id, &record.model_id, &record.model_version,
                &(0..3).map(|index| SpanVectorInput { index, int8: vec![1; 384], scale: 0.01,
                    start_word: index as usize * 4, end_word: (index as usize + 1) * 4,
                    content_version: genius_locus_kit::span_content_version::span_content_version(&drawer.content),
                }).collect::<Vec<_>>(), FIXTURE_NOW).unwrap();
        }
    }
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    let reply = session.call("moot_memory_recall_transcript", &args(json!({"query": "kettle descaled"}))).unwrap();
    assert_served(&reply, &a, &b, &c);
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}

#[test]
fn fact_search_hides_fact_whose_source_audit_fails() {
    let (session, storage, failed) = fixture_session();
    let [a, b, c] = seed_three(&session, "0");
    let mut facts = Vec::new();
    for (index, id) in [&a, &b, &c].into_iter().enumerate() {
        let filed = session.call("moot_file_fact", &args(json!({"subject": "KettleGrantFact", "predicate": "descaled", "object": format!("fixture-{index}"), "source_memory_id": id}))).unwrap();
        assert_eq!(filed["isError"], false, "{filed}");
        facts.push(filed["structuredContent"]["data"]["fact_id"].as_str().unwrap().to_owned());
    }
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    let reply = session.call("moot_fact_search", &args(json!({"query": "KettleGrantFact"}))).unwrap();
    assert_served(&reply, &facts[0], &facts[1], &facts[2]);
    assert!(!reply.to_string().to_lowercase().contains(&a.to_lowercase()), "{reply}");
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}

#[test]
fn canonical_fact_query_refills_past_fact_whose_source_audit_fails() {
    use locus_kit::{fact_enumeration::FactCanonicalValueStore, fact_query::KGFactCanonicalValue,
        kg_fact::KGFact, kg_fact_operational::KGAssertionKind};
    use sha2::{Digest, Sha256};

    let (session, storage, failed) = fixture_session();
    let mut ids = seed_three(&session, "0");
    ids.sort();
    let [a, b, c] = ids;
    {
        let coord = session.coord.lock().unwrap();
        let estate = coord.estate_for(&session.default.handle).unwrap();
        storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
        let shape = fact_extraction_kit::shape_catalog::FactShapeCatalog::shape_for_predicate("lives_in").unwrap().id;
        for (id, object) in [(&a, "Hidden"), (&b, "Visible"), (&c, "Refill")] {
            let drawer = estate.drawer_by_id(id).unwrap().unwrap();
            let mut fact = KGFact::new(Uuid::new_v4().to_string(), "Ceres".into(), "lives_in".into(),
                object.into(), drawer.id.clone(), FIXTURE_NOW);
            fact.source_digest = format!("{:x}", Sha256::digest(drawer.content.as_bytes()));
            estate.add_kg_fact(&fact).unwrap();
            FactCanonicalValueStore::insert(storage.row_store().as_ref(), &fact.id, &KGFactCanonicalValue {
                template_payload: None, source_attribution_proof: None,
                catalog_id: fact_extraction_kit::shape_catalog::FactShapeCatalog::CATALOG_ID.into(),
                catalog_digest: fact_extraction_kit::shape_catalog::FactShapeCatalog::DIGEST.into(),
                shape_id: shape.into(), predicate_id: "lives_in".into(), value_type: "text".into(),
                normalized_value: object.into(), temporal_precision: None, assertion_kind: KGAssertionKind::Asserted,
                polarity: "positive".into(), modality: "factual".into(), attribution: None, payload_version: 1,
            }).unwrap();
        }
    }
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    let reply = session.call("moot_fact_search", &args(json!({
        "subject": "Ceres", "predicates": ["lives_in"], "limit": 2
    }))).unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let facts = reply["structuredContent"]["data"]["facts"].as_array().unwrap();
    assert_endpoint_audits(storage.as_ref(), &a, &b);
    let audit_rows: Vec<_> = storage.audit_log().iterate(None, None, 1000).unwrap().into_iter()
        .filter(|event| event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value())
        .map(|event| event.row_id).collect();
    assert_eq!(audit_rows, vec![Uuid::parse_str(&b).unwrap()]);
    assert_eq!(facts.len(), 2, "{reply}");
    let objects: Vec<_> = facts.iter().map(|fact| fact["object"].as_str().unwrap()).collect();
    assert_eq!(objects, vec!["Visible", "Refill"]);
}

macro_rules! reclassify_fdc_cases {
    ($(($name:ident, $mode:literal)),+ $(,)?) => {$(
        #[test]
        fn $name() {
            let (session, storage, failed) = fixture_session();
            let [a, b, c] = seed_three(&session, "362.4");
            arm_grant(&session, storage.as_ref(), &failed, &a, &b);
            let reply = session.call("moot_reclassify_fdc", &args(json!({"mode": $mode}))).unwrap();
            assert_eq!(reply["isError"], false, "{reply}");
            let data = &reply["structuredContent"]["data"];
            assert_eq!(data["scanned"], 2, "{reply}");
            let changes = data["changes"].as_array().unwrap();
            let ids: Vec<_> = changes.iter().map(|change| change["id"].as_str().unwrap().to_lowercase()).collect();
            assert!(!ids.contains(&a.to_lowercase()), "{reply}");
            if $mode == "all" {
                assert!(ids.contains(&b.to_lowercase()), "{reply}");
                assert!(ids.contains(&c.to_lowercase()), "{reply}");
            }
            assert_endpoint_audits(storage.as_ref(), &a, &b);
            let audit_rows: Vec<_> = storage.audit_log().iterate(None, None, 1000).unwrap().into_iter()
                .filter(|event| event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value())
                .map(|event| event.row_id).collect();
            assert_eq!(audit_rows, vec![Uuid::parse_str(&b).unwrap()]);
        }
    )+};
}
reclassify_fdc_cases!(
    (reclassify_fdc_skips_drawer_whose_audit_fails_all, "all"),
    (reclassify_fdc_skips_drawer_whose_audit_fails_scorer, "scorer"),
);

macro_rules! maintenance_under_grant_cases {
    ($(($name:ident, $tool:literal, $wings:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let (session, storage, failed) = fixture_session();
            let [a, b, c] = seed_three(&session, "362.4");
            {
                let mut coord = session.coord.lock().unwrap();
                let corpus = crate::attached_corpus_support::attached_corpus(&coord, &session.default.handle,
                    Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
                coord.register_corpus(&session.default.handle, corpus).unwrap();
            }
            arm_grant(&session, storage.as_ref(), &failed, &a, &b);
            *failed.lock().unwrap() = None;
            if $tool == "moot_reindex" {
                // With c restricted too, every drawer is restricted: the derived-signal pass must leave them all out.
                let drawer = session.default.store.get_drawer(&c).unwrap().unwrap();
                let restricted = (drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6);
                storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_owned(), TypedValue::Bitmap(restricted))]),
                    &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(c.clone()))).unwrap();
                let reply = session.call($tool, &args(json!({}))).unwrap();
                assert_eq!(reply["isError"], false, "{reply}");
                assert_eq!(reply["structuredContent"]["data"]["maintenance"]["touched_wing_count"], 0, "{reply}");
            }
            let drawer = session.default.store.get_drawer(&c).unwrap().unwrap();
            let bitmap = (drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Elevated.raw_value() << 6);
            storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap))]),
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(c))).unwrap();
            let scratch = crate::scratch::ScratchDir::new("maintenance-grant");
            let path = scratch.join("seed.json");
            std::fs::write(&path, r#"{"format_version":1,"name":"maintenance-grant","records":[{"id":"imported","content":"imported ordinary note","event_time":"2026-09-09T00:00:00Z","wing":"imported","room":"notes"}]}"#).unwrap();
            let arguments = if $tool == "moot_json_import" { json!({"path": path.to_str().unwrap()}) } else { json!({}) };
            let reply = session.call($tool, &args(arguments)).unwrap();
            assert_eq!(reply["isError"], false, "{reply}");
            assert_eq!(reply["structuredContent"]["data"]["maintenance"]["touched_wing_count"], $wings, "{reply}");
            let rows: Vec<_> = storage.audit_log().iterate(None, None, 1000).unwrap().into_iter()
                .filter(|event| event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value()).collect();
            assert_eq!(rows.len(), 0, "{reply}");
        }
    )+};
}
maintenance_under_grant_cases!(
    (reindex_and_import_under_grant_write_no_audit_row_and_lift_no_drawer_reindex, "moot_reindex", 1),
    (reindex_and_import_under_grant_write_no_audit_row_and_lift_no_drawer_import, "moot_json_import", 1),
);

#[test]
fn connection_search_hides_tunnel_whose_endpoint_audit_fails() {
    let (session, storage, a, b, c) = endpoint_fixture(false);
    let reply = session.call("moot_connection_search", &args(json!({"memory_id": c}))).unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let text = reply.to_string().to_lowercase();
    assert!(!text.contains(&a.to_lowercase()), "{reply}");
    assert!(text.contains(&b.to_lowercase()), "{reply}");
    assert!(text.contains(&c.to_lowercase()), "{reply}");
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}

#[test]
fn memory_get_full_omits_far_endpoint_whose_audit_fails() {
    let (session, storage, a, b, c) = endpoint_fixture(false);
    let reply = session.call("moot_memory_get", &args(json!({"memory_id": c, "depth": "full"}))).unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let text = reply.to_string().to_lowercase();
    assert!(!text.contains(&a.to_lowercase()), "{reply}");
    assert!(text.contains(&b.to_lowercase()), "{reply}");
    assert!(text.contains(&c.to_lowercase()), "{reply}");
    assert_endpoint_audits(storage.as_ref(), &a, &b);
}

#[test]
fn memory_get_audits_in_request_order() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());
    let b1 = filed_memory(&session, "First restricted memory", "grant-order");
    let b2 = filed_memory(&session, "Second restricted memory", "grant-order");
    let storage = session.coord.lock().unwrap().migration_storage(&session.default.handle).unwrap();
    for id in [&b1, &b2] {
        let drawer = session.default.store.get_drawer(id).unwrap().unwrap();
        let bitmap = (drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6);
        storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.clone()))).unwrap();
    }
    session.unlock("restricted");
    let reply = session.call("moot_memory_get", &args(json!({"memory_ids": [b2, b1], "depth": "subject"}))).unwrap();
    assert_eq!(reply["isError"], false, "{reply}");
    let ids: Vec<_> = reply["structuredContent"]["data"]["memories"].as_array().unwrap().iter()
        .map(|row| row["memory_id"].as_str().unwrap()).collect();
    assert_eq!(ids, vec![b2.as_str(), b1.as_str()]);
    let coord = session.coord.lock().unwrap();
    let log = coord.audit_log(&session.default.handle).unwrap();
    let rows: Vec<_> = log.ordered_entries().into_iter()
        .filter(|entry| entry.verb == UnifiedAuditVerb::SensitivityReadUnderGrant)
        .map(|entry| entry.row_id).collect();
    let row = |id: &str| EntryUUID(Uuid::parse_str(id).unwrap().as_u128().to_be_bytes());
    assert_eq!(rows, vec![row(&b2), row(&b1)]);
}
