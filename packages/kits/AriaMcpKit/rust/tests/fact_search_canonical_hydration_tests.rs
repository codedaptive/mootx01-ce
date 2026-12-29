// codechi:test rit
//! Ordinary `moot_fact_search` attaches each fact's stored canonical value.
//! Ids are stored as the exact text written, so an uppercase and a lowercase
//! spelling of one UUID are two rows. The canonical row is keyed by the id as
//! written, and the Rust surface reads it by that stored id only. A canonical
//! row in the legacy Rust payload encoding is the typed error that names
//! `mootx01 upgrade`.
use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::fact_query::KGFactCanonicalValue;
use persistence_kit::TypedValue;

use crate::test_support;
use test_support::SelectedV2Session;

use crate::scratch;
use scratch::ScratchDir;

/// A SQLite estate in its own directory (its queue sibling is per directory).
/// Ids that differ only in letter case are separate rows, as in a populated
/// estate; every PersistenceKit backend stores an id as the exact text written.
/// The directory is a `ScratchDir`, removed when the test ends.
///
/// The guard is returned first so that it drops after the session: the SQLite
/// connection closes before its directory is removed.
fn session() -> (ScratchDir, SelectedV2Session) {
    let dir = ScratchDir::new("aria_mcp_canonical_hydration");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    (dir, SelectedV2Session::new(EstateRegistry::new_sqlite_with(&path, "aria-mcp-default",
        aria_mcp::estate_registry::EstateOpening::TRANSIENT,
        persistence_kit::EstateEncryptionConfig::plaintext()).expect("sqlite estate")))
}

fn value(object: &str) -> KGFactCanonicalValue {
    KGFactCanonicalValue {
        template_payload: None, source_attribution_proof: None,
        catalog_id: "fact-shapes-development-v1".into(), catalog_digest: "digest".into(),
        shape_id: "residence".into(), predicate_id: "lives_in".into(), value_type: "text".into(),
        normalized_value: object.into(), temporal_precision: None,
        assertion_kind: locus_kit::kg_fact_operational::KGAssertionKind::Asserted,
        polarity: "positive".into(), modality: "factual".into(), attribution: None, payload_version: 1,
    }
}

const SWIFT_ID: &str = "2A691720-47C1-5315-BB2E-254154ADBE43";
const RUST_ID: &str = "155b0169-c8f5-523d-a850-1a49435f9720";

/// Seeds one source-less fact per id with its canonical value.
fn seed(session: &SelectedV2Session) {
    let coordinator = session.coord.lock().unwrap();
    let handle = &session.default.handle;
    let estate = coordinator.estate_for(handle).unwrap();
    let storage = coordinator.inventory_snapshot_storage(handle).unwrap();
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    for (id, city) in [(SWIFT_ID, "Lisbon"), (RUST_ID, "Porto")] {
        let fact = locus_kit::kg_fact::KGFact::new(id.into(), "Ann".into(), "lives_in".into(), city.into(),
            String::new(), 1_700_000_000_000);
        estate.add_kg_fact(&fact).unwrap();
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), id, &value(city)).unwrap();
    }
}

fn search(session: &SelectedV2Session) -> serde_json::Value {
    let arguments: BTreeMap<String, JsonValue> =
        BTreeMap::from([("subject".to_string(), JsonValue::try_from(serde_json::json!("Ann")).unwrap())]);
    session.call("moot_fact_search", &arguments).expect("fact search must not be a transport fault")
}

#[test]
fn canonical_values_attach_to_uppercase_and_lowercase_fact_ids() {
    let (_dir, session) = session();
    seed(&session);
    let result = search(&session);
    assert_ne!(result["isError"], serde_json::json!(true), "{result}");
    let facts = result["structuredContent"]["data"]["facts"].as_array().expect("facts").clone();
    assert_eq!(facts.len(), 2, "{result}");
    for fact in facts {
        let object = fact["object"].as_str().unwrap();
        assert_eq!(fact["canonical_value"], serde_json::to_value(value(object)).unwrap(), "{fact}");
    }
}

#[test]
fn an_earlier_rust_payload_is_the_upgrade_error() {
    let (_dir, session) = session();
    seed(&session);
    {
        let coordinator = session.coord.lock().unwrap();
        let storage = coordinator.inventory_snapshot_storage(&session.default.handle).unwrap();
        let earlier = br#"{"catalog_id":"fact-shapes-development-v1","catalog_digest":"digest","shape_id":"residence","predicate_id":"lives_in","value_type":"text","normalized_value":"Lisbon","temporal_precision":null,"assertion_kind":"asserted","polarity":"positive","modality":"factual","attribution":null,"payload_version":1}"#;
        storage.row_store().update("kg_fact_canonical_values",
            BTreeMap::from([("canonical_payload".to_string(), TypedValue::Json(earlier.to_vec()))]),
            &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("kg_fact_canonical_values", "fact_id"),
                TypedValue::Text(SWIFT_ID.into()))).unwrap();
    }
    let result = search(&session);
    let text = result.to_string();
    assert!(text.contains("mootx01 upgrade"), "{result}");
    // The message is fixed text: no stored value (a peer-chosen id) reaches it.
    assert!(!text.contains(SWIFT_ID) && !text.contains(&SWIFT_ID.to_lowercase()), "{result}");
}

/// A canonical row filed under another spelling of the same UUID (a synced
/// peer can add one; the table is append-only) never attaches to the fact:
/// the value is read by the stored id only.
#[test]
fn a_row_under_another_spelling_of_the_id_never_attaches() {
    let (_dir, session) = session();
    seed(&session);
    {
        let coordinator = session.coord.lock().unwrap();
        let storage = coordinator.inventory_snapshot_storage(&session.default.handle).unwrap();
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &SWIFT_ID.to_lowercase(), &value("SPOOFED")).unwrap();
        FactCanonicalValueStore::insert(storage.row_store().as_ref(), &RUST_ID.to_uppercase(), &value("SPOOFED")).unwrap();
    }
    let result = search(&session);
    let facts = result["structuredContent"]["data"]["facts"].as_array().expect("facts").clone();
    assert_eq!(facts.len(), 2, "{result}");
    for fact in facts {
        let object = fact["object"].as_str().unwrap();
        assert_eq!(fact["canonical_value"], serde_json::to_value(value(object)).unwrap(), "{fact}");
    }
}
