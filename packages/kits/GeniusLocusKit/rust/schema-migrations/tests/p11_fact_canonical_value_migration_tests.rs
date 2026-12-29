#![cfg(feature = "migration-v1-12-to-v1-13")]
// codechi:test rit

use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::hydration::{historical_migration_schema, pre_p11_composite_schema};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::migrate_fact_canonical_values;
use locus_kit::{
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    kg_fact::KGFact,
};
use persistence_kit::{inmemory::InMemoryStorage, Storage, TypedValue};

const NOW: i64 = 1_790_100_000_000;

fn table_exists(storage: &dyn Storage, table: &str) -> bool {
    storage.row_store().count(table, None).is_ok()
}

#[test]
fn fresh_chain_admits_canonical_schema_before_current_stamp() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::CURRENT));
    let canonical = locus_kit::fact_enumeration::FactCanonicalValueStore::schema_declaration();
    assert!(storage.current_schema_version_for(&canonical.kit_id).unwrap() >= canonical.version);
    assert!(table_exists(storage.as_ref(), "kg_fact_canonical_values"));
}

#[test]
// slow: the source capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn v1_12_capsule_preserves_p03_p06_rows_and_retries() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let storage = store.storage().unwrap();
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p11-upgrade"), 0, 100).unwrap();
    storage.open(&genius_locus_kit::derivations::DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    storage.open(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    storage.open(&historical_migration_schema(pre_p11_composite_schema())).unwrap();
    let mut frame = CaptureFrame::new("P11 retained source text", CaptureChannel::Typed,
        "p11-migration", LatticeAnchor::udc("000"), "p11-tests", "deterministic");
    frame.wing = Some("Engineering".into());
    let drawer = coordinator.capture(&handle, frame, NOW).unwrap();
    let fact = KGFact::new("p11-preupgrade-fact".into(), "Dublin".into(), "capital-of".into(),
        "Ireland".into(), drawer.id.clone(), NOW);
    store.add_kg_fact(&fact).unwrap();
    storage.row_store().insert("derivation_results", std::collections::BTreeMap::from([
        ("id".into(), TypedValue::Text("p11-preserved-derivation".into())),
        ("result_digest".into(), TypedValue::Text("result-digest".into())),
        ("work_key_digest".into(), TypedValue::Text("work-key-digest".into())),
        ("source_id".into(), TypedValue::Text("source-1".into())),
        ("task_id".into(), TypedValue::Text("p03-task".into())),
        ("quality_profile_id".into(), TypedValue::Text("p03-quality".into())),
        ("outcome".into(), TypedValue::Text("complete".into())),
        ("created_at".into(), TypedValue::Int(NOW)),
        ("envelope".into(), TypedValue::Blob(vec![1, 2, 3])),
    ])).unwrap();
    storage.row_store().insert("corpus_wing_lexicon_payload", std::collections::BTreeMap::from([
        ("model_id".into(), TypedValue::Text("ppmi-v1/wing-1".into())),
        ("generation".into(), TypedValue::Text("generation-1".into())),
        ("term".into(), TypedValue::Text("term-1".into())),
        ("payload".into(), TypedValue::Blob(vec![4, 5, 6])),
    ])).unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_12, NOW).unwrap();
    assert!(!table_exists(storage.as_ref(), "kg_fact_canonical_values"));

    migrate_fact_canonical_values(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_13));
    assert!(table_exists(storage.as_ref(), "kg_fact_canonical_values"));
    assert_eq!(store.get_drawer(&drawer.id).unwrap().unwrap().content, "P11 retained source text");
    assert!(store.all_kg_facts().unwrap().iter().any(|row| row.id == fact.id));
    assert_eq!(storage.row_store().count("derivation_results", None).unwrap(), 1);
    assert_eq!(storage.row_store().count("corpus_wing_lexicon_payload", None).unwrap(), 1);

    migrate_fact_canonical_values(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW + 1).unwrap();
    assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().unwrap(), Some(EstateFormatVersion::V1_13));
    assert_eq!(storage.row_store().count("derivation_results", None).unwrap(), 1);
    assert_eq!(storage.row_store().count("corpus_wing_lexicon_payload", None).unwrap(), 1);
}
