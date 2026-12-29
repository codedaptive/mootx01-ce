// codechi:test rit
//! Identity refresh of a machine fact at each active-cluster state raw, through
//! the public publication path (`DrawerStore::publish_extracted_facts`). Twin of
//! Swift `FactIdentityRefreshStateTests`.
//!
//! LOCUSKIT_SPEC § FACT_EXTRACTION, Identity refresh: "Publication of a fact
//! whose id is stored, naming the same claim, refreshes an active-cluster
//! machine row in place", and the refresh appends one audit event, verb mutate.
//! The active cluster is state raws 0-3 (active, pending, contested, accepted),
//! and the publication's own predicate (`is_refreshable_fact_row`) admits all four.
//!
//! The refresh write (`refresh_stored_fact`) is admitted as `RowVerb::Mutate`
//! with the stored adjective bitmap as its prior. SubstrateLib's lifecycle table
//! makes mutate a self-loop on all four Cluster-A states. Each test proves that
//! re-publication keeps the id, the state and the trust raw, rewrites the
//! extractor model version, files no new row and appends exactly one mutate event.
//!
//! The fixtures write each state raw directly to adjective bits 0-5 so the
//! refresh is tested independently of state-transition setup. The accepted
//! fixture also writes trust raw 4 (derived) to bits 18-23 and checks the stored
//! trust is in 3-5 before re-publication, satisfying S-1. Other adjective fields
//! are preserved.

use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;
use persistence_kit::row_key_derivation::deterministic_row_key;
use persistence_kit::{Column, StoragePredicate, TypedValue};

use crate::scratch::ScratchDir;

const NOW: i64 = 1_790_000_000;
const SCHEMA: &str = "kgfact-extraction-v1";
const CONTENT: &str = "Jack's birthday is June 20th.";
const SOURCE_ID: &str = "11111111-1111-4111-8111-111111111111";

fn recipe(id: &str, version: &str) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: id.into(),
        provider_id: "test-provider".into(),
        model_id: "test-model".into(),
        model_version: version.into(),
        schema_version: SCHEMA.into(),
        extractor_kind: "closure".into(),
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 16,
        state_bitmap: 0,
    }
}

/// The claim the extractor publishes, under recipe model version `version`.
fn claim(id: &str, version: &str) -> KGFact {
    let mut fact = KGFact::new(
        id.to_string(),
        "Jack".to_string(),
        "birthday".to_string(),
        "June 20th".to_string(),
        SOURCE_ID.to_string(),
        NOW,
    );
    fact.evidence_quote = "Jack's birthday is June 20th".into();
    fact.extractor_model_version = version.into();
    fact.extraction_schema_version = SCHEMA.into();
    fact
}

/// Publishes the claim under recipe r1, moves the stored row to `raw`, then
/// activates recipe r2, which clears the source's extraction debt (bit 28) so
/// the next publication is not a replay. Re-publishes the claim under r2 and
/// asserts the SPEC behaviour: the publication succeeds and files no new row,
/// the row keeps its id, its state raw and its trust raw, the extractor model
/// version is rewritten, and exactly one new audit event, verb mutate, is appended.
fn refresh_at_raw(raw: i64) {
    let scratch = ScratchDir::new(&format!("fact-identity-refresh-{raw}"));
    let path = scratch.file("fact_identity_refresh.sqlite");
    let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store");
    let storage = store.storage().expect("storage");
    let recipes = FactExtractorModelStore::new(storage.clone());
    recipes.upsert(&recipe("recipe-r1", "r1")).unwrap();
    recipes.activate("recipe-r1").unwrap();
    let mut source = Drawer::new(SOURCE_ID, CONTENT, "00000000-0000-4000-8000-000000000001", "bilby", NOW, "test-v1");
    source.udc_code = "001".into();
    store.add_drawer(&source, NOW).unwrap();
    let fact_id = format!("refresh-state-fact-{raw}");
    let filed = store
        .publish_extracted_facts(SOURCE_ID, CONTENT, "recipe-r1", &[claim(&fact_id, "r1")], NOW)
        .expect("first publication");
    assert_eq!(filed, Some(1));

    // State occupies adjective bits 0-5. The accepted fixture needs derived
    // trust (raw 4, bits 18-23) to satisfy S-1; all other fields stay intact.
    let stored = store.get_kg_fact(&fact_id).unwrap().expect("stored fact");
    let mut adjective = (stored.adjective_bitmap & !63) | raw;
    if raw == 3 {
        adjective = (adjective & !(63 << 18)) | (4 << 18);
    }
    storage
        .row_store()
        .update(
            "kg_facts",
            BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
            &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(fact_id.clone())),
        )
        .expect("write state raw");
    if raw == 3 {
        let accepted = store.get_kg_fact(&fact_id).unwrap().expect("accepted fixture");
        let trust_raw = (accepted.adjective_bitmap >> 18) & 63;
        assert!((3..=5).contains(&trust_raw), "accepted fixture must satisfy S-1: trust raw {trust_raw}");
    }

    recipes.upsert(&recipe("recipe-r2", "r2")).unwrap();
    recipes.activate("recipe-r2").unwrap();
    let row_key = deterministic_row_key(&fact_id).to_string();
    let before = store.audit_events_for_row(&row_key).unwrap().len();
    let before_refresh = store.get_kg_fact(&fact_id).unwrap().expect("stored fact before re-publication");
    let trust_raw_before = (before_refresh.adjective_bitmap >> 18) & 63;

    let filed = store
        .publish_extracted_facts(SOURCE_ID, CONTENT, "recipe-r2", &[claim(&fact_id, "r2")], NOW + 60)
        .expect("re-publication refreshes the stored row");
    assert_eq!(filed, Some(0), "state raw {raw}: the refresh files no new row");
    let row = store.get_kg_fact(&fact_id).unwrap().expect("refreshed fact");
    assert_eq!(row.id, fact_id);
    assert_eq!(row.adjective_bitmap & 63, raw, "state raw {raw}: the state is kept");
    let trust_raw = (row.adjective_bitmap >> 18) & 63;
    assert_eq!(trust_raw, trust_raw_before, "state raw {raw}: the trust raw is kept");
    assert_eq!(row.extractor_model_version, "r2", "state raw {raw}: the version is rewritten");
    let events = store.audit_events_for_row(&row_key).unwrap();
    let appended: Vec<&str> = events[before..].iter().map(|event| event.verb.as_str()).collect();
    assert_eq!(appended, vec!["mutate"], "state raw {raw}: exactly one new mutate event");
}

/// Raw 0 (active): refreshes in place through the mutate self-loop.
#[test]
fn active_row_refreshes_in_place() {
    refresh_at_raw(0);
}

/// Raw 1 (pending): refreshes in place through the mutate self-loop.
#[test]
fn pending_row_refreshes_in_place() {
    refresh_at_raw(1);
}

/// Raw 2 (contested): refreshes in place through the mutate self-loop.
#[test]
fn contested_row_refreshes_in_place() {
    refresh_at_raw(2);
}

/// Raw 3 (accepted): refreshes in place through the mutate self-loop with S-1-valid trust.
#[test]
fn accepted_row_refreshes_in_place() {
    refresh_at_raw(3);
}
