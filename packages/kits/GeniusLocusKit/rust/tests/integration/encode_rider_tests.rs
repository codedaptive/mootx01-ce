// Integration-group encode rider test via the test-seams entry. It joins a real
// Estate, InMemory drawer store, and VectorStore schema (rule 11).
use genius_locus_kit::run_encode_rider_seam as run_encode_rider;
use std::sync::{Arc, Mutex};

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{DrawerStore, ENCODE_COMPLETE_VERB};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};
use synapsekit::VectorStore;
use uuid::Uuid;

type CentroidFold = Arc<dyn Fn(&[String], i64) -> Result<(), String> + Send + Sync>;

const NOW: i64 = 1_700_000_000_000;
const DELIVERED_MS: i64 = 1_900_000_000_125;

#[test]
fn encode_rider_stamps_the_delivered_instant() {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(Arc::clone(&store), OwnerCredentials::new("encode-rider-test"), None)
        .expect("create in-memory estate");
    let inputs = [
        ("00000000-0000-4000-8000-000000000001", "Batch S4 used Rhenium wire. Tests on Rhenium passed. Labs shipped Rhenium early."),
        ("00000000-0000-4000-8000-000000000002", "Marta Kowalski moved the Gdansk warehouse to Rotterdam in March 2024. The Rotterdam lease costs 48000 euros. Kowalski signed the lease on 3 March."),
        ("00000000-0000-4000-8000-000000000003", "Calibration of the Rhenium furnace failed twice on Tuesday."),
    ];
    let ids: Vec<String> = inputs.iter().map(|(id, text)| {
        let mut drawer = Drawer::new(*id, *text, "test-parent", "encode-rider-test", NOW, "test-v1");
        drawer.udc_code = "001".to_string();
        store.add_drawer(&drawer, NOW).expect("add drawer");
        (*id).to_string()
    }).collect();

    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&VectorStore::schema_declaration()).expect("open vector schema");
    let vectors = Arc::new(VectorStore::new(Arc::clone(&storage), None));
    let calls = Arc::new(Mutex::new(Vec::<(Vec<String>, i64)>::new()));
    let recorded = Arc::clone(&calls);
    let fold: CentroidFold = Arc::new(move |drawer_ids, instant| {
        recorded.lock().unwrap().push((drawer_ids.to_vec(), instant));
        Ok(())
    });
    let pending = Mutex::new(None);

    run_encode_rider(&estate, None, &pending, false, Some(&vectors), Some(&fold), &ids,
        "unit-session-1", DELIVERED_MS);

    let calls = calls.lock().unwrap();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, ids);
    assert_eq!(calls[0].1, 1_900_000_000_125);

    let rows = storage.row_store().query("vectors", None, &[], None, None).unwrap();
    for id in &ids {
        let lane: Vec<_> = rows.iter().filter(|row| {
            row.get("item_id") == Some(&TypedValue::Text(id.clone()))
                && row.get("model_id") == Some(&TypedValue::Text("distillation-features-v1".into()))
        }).collect();
        assert_eq!(lane.len(), 1, "expected one fingerprint for {id}");
        assert_eq!(lane[0].get("filed_at"), Some(&TypedValue::Timestamp(1_900_000_000_125)));
    }

    let events = estate.audit_events(None, 100).expect("read estate audit events");
    let markers: Vec<_> = events.iter().filter(|event| event.verb == ENCODE_COMPLETE_VERB).collect();
    if std::env::var("MOOTX01_ENCODE_MARKERS").map(|v| v != "off").unwrap_or(true) {
        assert_eq!(markers.len(), 1);
        assert_eq!(markers[0].row_id.0, Uuid::parse_str(&ids[0]).unwrap().as_u128());
        assert_eq!(markers[0].hlc.physical_time, 1_900_000_000_125);
        assert_eq!(markers[0].reason.as_deref(), Some("session=unit-session-1 rows=3"));
    } else {
        assert!(markers.is_empty());
    }
}
