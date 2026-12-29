use std::{collections::BTreeMap, sync::{Arc, atomic::AtomicBool}};
use super::receiver_gate_refusal_helpers::{BirthdayExtractor, FaultStorage, TEXT};
use genius_locus_kit::{EstateCoordinator, EstateHandle,
    derivation_receiver::DerivationReceiverPolicies,
    derivations::{DerivationAcceptancePolicy, DerivationDisposition, DerivationResult, DerivationStore}};
use locus_kit::{adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel,
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials}, fact_derivation_binding::FactDerivationBindingStore,
    fact_enumeration::FactCanonicalValueStore, frames::CaptureFrame};
use persistence_kit::{inmemory::InMemoryStorage, *};
use uuid::Uuid;

pub const NOW: i64 = 1_790_000_000_000;
pub struct Peer { pub coordinator: EstateCoordinator, pub handle: EstateHandle, pub storage: Arc<dyn Storage> }
fn peer(id: Uuid, fail: Arc<AtomicBool>) -> Peer {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(id));
    let storage: Arc<dyn Storage> = Arc::new(FaultStorage { inner, fail });
    let seed = InMemoryDrawerStore::with_dyn_storage(storage.clone(), NOW, None).unwrap();
    seed.set_meta("estate_uuid", &id.to_string()).unwrap();
    drop(seed);
    let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage.clone(), NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("receiver-gate"), 0, 100).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&FactDerivationBindingStore::schema_declaration()).unwrap();
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    Peer { coordinator, handle, storage }
}
fn rows(peer: &Peer, table: &str) -> Vec<StorageRow> {
    peer.storage.row_store().query(table, None, &[], None, None).unwrap()
}
fn copy(a: &Peer, b: &Peer, table: &str, predicate: impl Fn(&StorageRow) -> bool) {
    let key = if table == "kg_fact_canonical_values" { "fact_id" } else { "id" };
    for row in rows(a, table).into_iter().filter(predicate) {
        b.storage.row_store().upsert(table, row.values, &[key.into()]).unwrap();
    }
}
fn capture(a: &Peer, text: &str) -> String {
    let mut frame = CaptureFrame::new(text, CaptureChannel::Typed, "receiver-gate", LatticeAnchor::udc("004"),
        "receiver-gate", "receiver-gate-v1");
    frame.lineage_id = Some(Uuid::new_v4());
    frame.sensitivity = AdjectiveSensitivity::Normal;
    a.coordinator.capture(&a.handle, frame, NOW).unwrap().id
}
fn result_for(a: &Peer, source: &str) -> DerivationResult {
    a.coordinator.accepted_fact_derivation(&a.handle, source).unwrap().unwrap()
}
fn policy(result: &DerivationResult, ranks: BTreeMap<String, i64>) -> DerivationAcceptancePolicy {
    let work = &result.work_key;
    DerivationAcceptancePolicy::new(work.task_id.clone(), work.semantic_recipe_id.clone(),
        work.catalog_id.clone(), work.target_policy_revision.clone(), ranks)
}
fn transfer_result(a: &Peer, b: &Peer, result: &DerivationResult) {
    for table in ["derivation_results", "derivation_result_parts"] {
        let column = if table == "derivation_results" { "id" } else { "result_id" };
        copy(a, b, table, |row| row.get(column) == Some(&TypedValue::Text(result.result_id.clone())));
    }
}
pub struct Fixture {
    pub receiver: Peer, pub policies: DerivationReceiverPolicies, pub refreshed: DerivationResult,
    pub failure: Arc<AtomicBool>, pub first_id: String,
}
impl Fixture {
    pub fn new(refuse_refresh: bool) -> Self {
        let id = Uuid::new_v4();
        let failure = Arc::new(AtomicBool::new(false));
        let mut a = peer(id, Arc::new(AtomicBool::new(false)));
        let b = peer(id, failure.clone());
        let source = capture(&a, TEXT);
        a.coordinator.activate_fact_extractor(Arc::new(BirthdayExtractor::new("first", 0.99)), "first-recipe", &a.handle).unwrap();
        assert_eq!(a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW).unwrap().facts_filed, 1);
        let first = result_for(&a, &source);
        for table in ["nodes", "drawers", "kg_facts", "fact_derivation_bindings", "kg_fact_canonical_values"] {
            copy(&a, &b, table, |_| true);
        }
        transfer_result(&a, &b, &first);
        let initial = DerivationReceiverPolicies::new(vec![policy(&first, BTreeMap::from([(first.quality_profile_id.clone(), 1)]))], vec![]);
        assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &first.result_id, &initial, NOW).unwrap(), DerivationDisposition::Accepted);
        let fact_id = match rows(&b, "kg_facts")[0].get("id").unwrap() { TypedValue::Text(id) => id.clone(), other => panic!("fact id: {other:?}") };
        a.coordinator.activate_fact_extractor(Arc::new(BirthdayExtractor::new("second", 0.65)), "second-recipe", &a.handle).unwrap();
        assert_eq!(a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW + 10_000).unwrap().completed_sources, 1);
        let refreshed = result_for(&a, &source);
        transfer_result(&a, &b, &refreshed);
        if refuse_refresh {
            let held = rows(&b, "kg_facts").into_iter().find(|r| r.get("id") == Some(&TypedValue::Text(fact_id.clone()))).unwrap();
            let prior = match held.get("adjectiveBitmap").unwrap() { TypedValue::Bitmap(n) | TypedValue::Int(n) => *n, other => panic!("bitmap: {other:?}") };
            b.storage.row_store().update("kg_facts", BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap((prior & !63) | 3))]),
                &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(fact_id.clone()))).unwrap();
            let mut canonical = FactCanonicalValueStore::values(b.storage.row_store().as_ref(), std::slice::from_ref(&fact_id)).unwrap().remove(&fact_id).unwrap();
            canonical.normalized_value = "June 21".into();
            FactCanonicalValueStore::insert(b.storage.row_store().as_ref(), &fact_id, &canonical).unwrap();
        }
        // Keep generating distinct empty sources until their result sorts after the refresh.
        let later = loop {
            let source2 = capture(&a, "A friendly hello.");
            a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW + 20_000).unwrap();
            let result = result_for(&a, &source2);
            if result.result_id > refreshed.result_id {
                copy(&a, &b, "drawers", |row| row.get("id") == Some(&TypedValue::Text(source2.clone())));
                transfer_result(&a, &b, &result);
                break result;
            }
        };
        let ranks = BTreeMap::from([(first.quality_profile_id.clone(), 1), (refreshed.quality_profile_id.clone(), 2), (later.quality_profile_id.clone(), 2)]);
        let policies = DerivationReceiverPolicies::new(vec![policy(&first, ranks.clone()), policy(&refreshed, ranks.clone()), policy(&later, ranks)], vec![]);
        Self { receiver: b, policies, refreshed, failure, first_id: first.result_id }
    }
}

