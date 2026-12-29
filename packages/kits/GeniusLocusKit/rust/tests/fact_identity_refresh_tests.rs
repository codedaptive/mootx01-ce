// codechi:test rit
//! The identity refresh (LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh)
//! through the duty: a re-extraction that produces a claim
//! already stored keeps the stored row, refreshed in place. Twin of Swift
//! `FactIdentityRefreshTests`.
use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactAssertionKind, FactCandidate, FactExtractionError, FactExtractionRequest, FactExtractionResponse,
    FactExtractor, FactExtractorKind, FactExtractorModelSpec,
};
use genius_locus_kit::derivations::{DerivationIdentity, DerivationStore, FactDerivationAdapter};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use locus_kit::tunnel::Tunnel;
use persistence_kit::{Column, Storage, StoragePredicate, StorageRow, TypedValue};

const NOW: i64 = 1_700_000_000_000;
const TEXT: &str = "Jack's birthday is June 20th. Riley works in Toronto.";
const BIRTHDAY: &str = "Jack's birthday is June 20th.";
const WORK: &str = "Riley works in Toronto.";
/// Fact ids the replay test mints per recipe (the audit read takes UUID ids).
const FIRST_ID: &str = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
const SECOND_ID: &str = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb";
const REFRESHED: &str = "refreshed by grounded extraction generation";

fn spec(model: &str) -> FactExtractorModelSpec {
    FactExtractorModelSpec {
        provider_id: "refresh-test-provider".into(), model_id: model.into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16_384, maximum_facts_per_source: 8,
    }
}

/// Returns the birthday claim and, when set, the work claim at the given confidences.
struct Extractor(FactExtractorModelSpec, Option<f64>, Option<f64>);
impl FactExtractor for Extractor {
    fn spec(&self) -> &FactExtractorModelSpec { &self.0 }
    fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
        let candidate = |subject: &str, predicate: &str, object: &str, quote: &str, confidence: f64| FactCandidate {
            source_attribution_proof: None, subject: subject.into(), predicate: predicate.into(), object: object.into(),
            evidence_quote: quote.into(), confidence, assertion_kind: FactAssertionKind::Asserted, search_aliases: vec![],
        };
        let mut candidates = Vec::new();
        if let Some(confidence) = self.1 { candidates.push(candidate("Jack", "birthday", "June 20th", BIRTHDAY, confidence)); }
        if let Some(confidence) = self.2 { candidates.push(candidate("Riley", "works-in", "Toronto", WORK, confidence)); }
        Ok(FactExtractionResponse {
            source_digest: request.source_digest.clone(), provider_id: self.0.provider_id.clone(),
            model_id: self.0.model_id.clone(), model_version: self.0.model_version.clone(),
            schema_version: self.0.schema_version.clone(), candidates,
        })
    }
}

fn open(owner: &str) -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>, Arc<dyn Storage>) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new(owner), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    (coordinator, handle, store, storage)
}

fn capture(coordinator: &EstateCoordinator, handle: &EstateHandle) -> String {
    coordinator.capture(handle, CaptureFrame::new(TEXT, CaptureChannel::Typed, "refresh", LatticeAnchor::udc("000"),
        "refresh-test", "test-v1"), NOW).unwrap().id
}

/// One extraction pass under a new recipe.
fn pass(coordinator: &mut EstateCoordinator, handle: &EstateHandle, model: &str, recipe: &str,
        birthday: Option<f64>, work: Option<f64>, at: i64) {
    coordinator.activate_fact_extractor(Arc::new(Extractor(spec(model), birthday, work)), recipe, handle).unwrap();
    let report = coordinator.run_fact_extraction_batch(handle, 16, NOW + at).unwrap();
    assert_eq!(report.completed_sources, 1);
}

fn rows(storage: &Arc<dyn Storage>, source: &str) -> Vec<StorageRow> {
    storage.row_store().query("kg_facts", Some(&StoragePredicate::Eq(Column::new("kg_facts", "sourceDrawerID"),
        TypedValue::Text(source.into()))), &[], None, None).unwrap()
}

fn row<'a>(rows: &'a [StorageRow], subject: &str) -> &'a StorageRow {
    rows.iter().find(|row| row.get("subject") == Some(&TypedValue::Text(subject.into()))).unwrap()
}

fn text(row: &StorageRow, column: &str) -> String {
    match row.get(column) { Some(TypedValue::Text(value)) => value.clone(), _ => String::new() }
}

fn int(row: &StorageRow, column: &str) -> i64 {
    match row.get(column) { Some(TypedValue::Int(value) | TypedValue::Bitmap(value)) => *value, _ => -1 }
}

fn band(row: &StorageRow) -> i64 { (int(row, "operationalBitmap") >> 10) & 7 }

fn refresh_events(store: &InMemoryDrawerStore, id: &str) -> Vec<substrate_lib::verbs::AuditEvent> {
    store.audit_events_for_row(id).unwrap().into_iter()
        .filter(|event| event.reason.as_deref().is_some_and(|reason| reason.starts_with(REFRESHED))).collect()
}

/// Swift: `newRecipeRefreshesInPlace`.
#[test]
fn a_new_recipe_refreshes_an_identical_fact_in_place() {
    let (mut coordinator, handle, store, storage) = open("refresh-in-place");
    let source = capture(&coordinator, &handle);
    pass(&mut coordinator, &handle, "first", "first-recipe", Some(0.5), None, 0);
    let before = rows(&storage, &source);
    let id = text(row(&before, "Jack"), "id");
    assert_eq!(band(row(&before, "Jack")), 1, "low");
    let mut tunnel = Tunnel::new("refresh-tunnel".into(), "w".into(), "refresh".into(), "w".into(), "refresh".into(),
        "about the birthday".into(), "refresh-test".into(), NOW);
    tunnel.source_drawer_id = Some(source.clone()); tunnel.target_drawer_id = Some(id.clone());
    store.add_tunnel(&tunnel).unwrap();

    pass(&mut coordinator, &handle, "second", "second-recipe", Some(0.97), None, 10_000);
    let after = rows(&storage, &source);
    assert_eq!(after.len(), 1, "no second row and nothing retired");
    let refreshed = row(&after, "Jack");
    assert_eq!(text(refreshed, "id"), id);
    assert_eq!(int(refreshed, "adjectiveBitmap") & 63, 0, "still active");
    assert_eq!(band(refreshed), 6, "certain");
    assert_ne!(int(refreshed, "operationalBitmap") & KGFact::PROVISIONAL_MASK, 0, "still provisional: never reviewed");
    assert_eq!(text(refreshed, "extractorModelID"), "second");
    let accepted = coordinator.accepted_fact_derivation(&handle, &source).unwrap().unwrap();
    assert_eq!(accepted.package_id, "second@1");
    assert_eq!(text(refreshed, "derivation_result_id"), accepted.result_id);
    assert_eq!(store.get_tunnel("refresh-tunnel").unwrap().unwrap().target_drawer_id.as_deref(), Some(id.as_str()));
    let served: Vec<String> = coordinator.recall_kg_facts(&handle).unwrap().into_iter()
        .filter(|fact| fact.source_drawer_id == source).map(|fact| fact.id).collect();
    assert_eq!(served, vec![id.clone()]);
    let events = refresh_events(&store, &id);
    assert_eq!(events.len(), 1);
    let reason = events[0].reason.clone().unwrap();
    assert!(reason.contains("confidence band 1 -> 6"), "{reason}");
    assert!(reason.contains("refresh-test-provider|first|1|kgfact-extraction-v1 -> refresh-test-provider|second|1|kgfact-extraction-v1"), "{reason}");
}

/// Swift: `reviewedFactKeepsItsOutcome`.
#[test]
fn a_reviewed_fact_keeps_its_review_outcome_through_a_refresh() {
    let (mut coordinator, handle, _store, storage) = open("refresh-reviewed");
    let source = capture(&coordinator, &handle);
    pass(&mut coordinator, &handle, "first", "first-recipe", Some(0.5), None, 0);
    let id = text(row(&rows(&storage, &source), "Jack"), "id");
    coordinator.accept_kg_fact(&handle, &id, "reviewer", NOW + 5_000).unwrap();

    pass(&mut coordinator, &handle, "second", "second-recipe", Some(0.97), None, 10_000);
    let after = rows(&storage, &source);
    let refreshed = row(&after, "Jack");
    assert_eq!(text(refreshed, "id"), id);
    assert_eq!(int(refreshed, "operationalBitmap") & KGFact::PROVISIONAL_MASK, 0, "the accept survives");
    assert_eq!(band(refreshed), 6);
}

/// Swift: `withdrawnFactStaysWithdrawn`.
#[test]
fn a_withdrawn_fact_stays_withdrawn_and_is_not_filed_again() {
    let (mut coordinator, handle, store, storage) = open("refresh-withdrawn");
    let source = capture(&coordinator, &handle);
    pass(&mut coordinator, &handle, "first", "first-recipe", Some(0.5), None, 0);
    let id = text(row(&rows(&storage, &source), "Jack"), "id");
    coordinator.decline_kg_fact(&handle, &id, "reviewer", None, NOW + 5_000).unwrap();
    let declined = row(&rows(&storage, &source), "Jack").clone();

    pass(&mut coordinator, &handle, "second", "second-recipe", Some(0.97), None, 10_000);
    let after = rows(&storage, &source);
    assert_eq!(after.len(), 1, "the claim is not filed again under a new id");
    let kept = row(&after, "Jack");
    assert_eq!(text(kept, "id"), id);
    assert_eq!(int(kept, "adjectiveBitmap") & 63, 18, "withdrawn");
    assert_eq!(kept.values, declined.values, "a withdrawn row is never written");
    assert!(refresh_events(&store, &id).is_empty());
}

/// Swift: `omittedAndFloorCutFactsSurvive`.
#[test]
fn an_omitted_fact_survives_unchanged_and_a_floor_cut_fact_stops_being_served() {
    let (mut coordinator, handle, _store, storage) = open("refresh-omitted");
    let source = capture(&coordinator, &handle);
    pass(&mut coordinator, &handle, "first", "first-recipe", Some(0.7), Some(0.7), 0);
    let before = rows(&storage, &source);
    let work = row(&before, "Riley").clone();
    let birthday_id = text(row(&before, "Jack"), "id");

    // The second pass judges the work claim under the floor: it is cut before
    // staging, so its stored row is omitted, not retracted.
    coordinator.provision_fact_confidence_floor(&handle, 0.6, 0).unwrap();
    pass(&mut coordinator, &handle, "second", "second-recipe", Some(0.97), Some(0.3), 10_000);
    let after = rows(&storage, &source);
    assert_eq!(after.len(), 2);
    assert_eq!(row(&after, "Riley").values, work.values, "the omitted row is neither retired nor rewritten");
    let served: Vec<String> = coordinator.recall_kg_facts(&handle).unwrap().into_iter()
        .filter(|fact| fact.source_drawer_id == source).map(|fact| fact.id).collect();
    assert_eq!(served, vec![birthday_id], "the floor-cut fact is no longer served; the refreshed one is");
}

/// Swift: `sameRecipeReplayIsANoOp`: a replay of the same recipe after a
/// refresh is retained, with no write and no audit entry. (That the artifact
/// carries the inherited id is proven by the P14 receiver tests,
/// where the artifact's ids must name the peer's rows.)
#[test]
fn a_same_recipe_replay_after_a_refresh_is_a_no_op() {
    let (mut coordinator, handle, store, storage) = open("refresh-replay");
    let source_id = capture(&coordinator, &handle);
    let source = store.get_drawer(&source_id).unwrap().unwrap();
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let derivations = DerivationStore::new(Arc::clone(&storage));
    let fact = |id: &str, model: &FactExtractorModelSpec, band: i64| {
        let mut fact = KGFact::new(id.into(), "Jack".into(), "birthday".into(), "June 20th".into(), source_id.clone(), NOW);
        fact.added_by = "distilled-fact-duty".into();
        fact.evidence_quote = BIRTHDAY.into();
        fact.evidence_start = 0; fact.evidence_start_utf8_byte = 0;
        fact.evidence_end = BIRTHDAY.chars().count() as i64; fact.evidence_end_utf8_byte = BIRTHDAY.len() as i64;
        fact.source_digest = DerivationIdentity::content_digest(TEXT);
        fact.extractor_provider_id = model.provider_id.clone(); fact.extractor_model_id = model.model_id.clone();
        fact.extractor_model_version = model.model_version.clone(); fact.extraction_schema_version = model.schema_version.clone();
        fact.operational_bitmap = (2 | (band << 10)) | KGFact::PROVISIONAL_MASK;
        fact
    };
    let first = spec("first");
    coordinator.activate_fact_extractor(Arc::new(Extractor(first.clone(), Some(0.5), None)), "first-recipe", &handle).unwrap();
    let first_recipe = active_recipe(&storage);
    assert_eq!(FactDerivationAdapter::publish(&estate_id, &source, &first_recipe, &first, &[fact(FIRST_ID, &first, 1)],
        coordinator.estate_for(&handle).unwrap(), &derivations, NOW).unwrap(), Some(1));

    let second = spec("second");
    coordinator.activate_fact_extractor(Arc::new(Extractor(second.clone(), Some(0.97), None)), "second-recipe", &handle).unwrap();
    let second_recipe = active_recipe(&storage);
    // The second recipe mints its own id; the stored id wins.
    assert_eq!(FactDerivationAdapter::publish(&estate_id, &source, &second_recipe, &second, &[fact(SECOND_ID, &second, 6)],
        coordinator.estate_for(&handle).unwrap(), &derivations, NOW + 10_000).unwrap(), Some(0));
    let work = FactDerivationAdapter::work_key(&estate_id, &source);
    let selected = derivations.accepted(&work).unwrap().unwrap();
    assert_eq!(selected.provider_recipe_id, second_recipe);
    let refreshed = rows(&storage, &source_id);
    assert_eq!(refreshed.iter().map(|row| text(row, "id")).collect::<Vec<_>>(), vec![FIRST_ID.to_string()]);
    assert_eq!(refresh_events(&store, FIRST_ID).len(), 1);

    // The same recipe again: the same inherited id, so the same artifact, so a
    // replay: retained, no write, no audit entry.
    assert_eq!(FactDerivationAdapter::publish(&estate_id, &source, &second_recipe, &second, &[fact(SECOND_ID, &second, 6)],
        coordinator.estate_for(&handle).unwrap(), &derivations, NOW + 20_000).unwrap(), Some(0));
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id, selected.result_id);
    let again: Vec<BTreeMap<String, TypedValue>> = rows(&storage, &source_id).into_iter().map(|row| row.values).collect();
    assert_eq!(again, refreshed.into_iter().map(|row| row.values).collect::<Vec<_>>());
    assert_eq!(refresh_events(&store, FIRST_ID).len(), 1);
}

/// The registry's active recipe id (the duty derives it from the given name).
fn active_recipe(storage: &Arc<dyn Storage>) -> String {
    locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(Arc::clone(storage)).active().unwrap().unwrap().recipe_id
}

/// Swift: `inheritanceIsScopedToTheWorkKey`.
#[test]
fn inheritance_takes_only_rows_bound_to_the_publications_work_key() {
    let (mut coordinator, handle, store, storage) = open("refresh-work-key");
    let source_id = capture(&coordinator, &handle);
    pass(&mut coordinator, &handle, "first", "first-recipe", Some(0.5), None, 0);
    let stored = text(row(&rows(&storage, &source_id), "Jack"), "id");
    let source = store.get_drawer(&source_id).unwrap().unwrap();
    let mut candidate = KGFact::new("minted".into(), "Jack".into(), "birthday".into(), "June 20th".into(), source_id.clone(), NOW);
    candidate.evidence_quote = BIRTHDAY.into();
    candidate.source_digest = DerivationIdentity::content_digest(TEXT);
    candidate.extraction_schema_version = "v2".into();
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let work = FactDerivationAdapter::work_key(&estate_id, &source).digest().unwrap();
    let typed = FactDerivationAdapter::typed_work_key(&estate_id, &source).digest().unwrap();
    let ids = |digest: &str| store.inherit_stored_fact_identities(&source_id, digest, std::slice::from_ref(&candidate)).unwrap()
        .into_iter().map(|fact| fact.id).collect::<Vec<_>>();
    assert_eq!(ids(&work), vec![stored]);
    assert_eq!(ids(&typed), vec!["minted".to_string()]);
}
