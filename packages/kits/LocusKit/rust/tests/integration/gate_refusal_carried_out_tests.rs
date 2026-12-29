//! Gate refusals from source transactions must retain their LocusKit error.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{DrawerStore, FACT_REFRESH_GATE_REFUSAL};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_derivation_binding::{
    FactDerivationPublicationContext, FactDerivationPublicationDecision, FactDerivationSourceGuard,
};
use persistence_kit::{Column, RowStore, StoragePredicate, TypedValue};
use substrate_lib::row_state::RowVerb;

use crate::gate_refusal_fixture::{claim, plant_forbidden, published_store, CONTENT, NOW, SOURCE};

#[test]
fn fact_replacement_gate_refusal_is_invalid_content() {
    let store = published_store();
    let result = store.publish_extracted_facts(SOURCE, CONTENT, "recipe-r2", &[claim("fact-new", "r2")], NOW + 60);
    let Err(LocusKitError::InvalidContent(text)) = result else { panic!("{result:?}") };
    assert_eq!(text, "fact replacement rejected by audit gate: illegal state transition: safety invariant violation: I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)");
    assert!(store.get_kg_fact("fact-new").unwrap().is_none());
}

#[test]
fn fact_replacement_with_derivation_gate_refusal_is_invalid_content() {
    let store = published_store();
    let context = FactDerivationPublicationContext::new("result-1", "work-1", "revision-1", 0);
    let mut accept = |_: &dyn RowStore, _: &FactDerivationSourceGuard|
        -> Result<FactDerivationPublicationDecision, LocusKitError> {
        Ok(FactDerivationPublicationDecision::Publish)
    };
    let result = store.publish_extracted_facts_with_derivation(
        SOURCE, CONTENT, "recipe-r2", &[claim("fact-new", "r2")], NOW + 60, &context, &mut accept);
    let Err(LocusKitError::InvalidContent(text)) = result else { panic!("{result:?}") };
    assert_eq!(text, "fact replacement rejected by audit gate: illegal state transition: safety invariant violation: I-22: secret row cannot be exportable (sensitivity=secret + exportability=public)");
    assert!(store.get_kg_fact("fact-new").unwrap().is_none());
}

#[test]
fn fact_refresh_gate_refusal_is_invalid_content() {
    let store = published_store();
    // Accepted with verbatim trust fails S-1; clearing sensitivity and exportability prevents I-22 and S-4 firing first.
    let fact = store.get_kg_fact("fact-old").unwrap().unwrap().adjective_bitmap;
    let accepted = (fact & !(63 | (63 << 6) | (63 << 12) | (63 << 18))) | 3;
    store.storage().unwrap().row_store().update("kg_facts",
        BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap(accepted))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("fact-old".into()))).unwrap();
    let result = store.publish_extracted_facts(SOURCE, CONTENT, "recipe-r2", &[claim("fact-old", "r2")], NOW + 60);
    let Err(LocusKitError::InvalidContent(text)) = result else { panic!("{result:?}") };
    assert_eq!(text, "fact refresh rejected by audit gate: illegal state transition: safety invariant violation: S-1: accepted row must have trust canonical, derived or proposed");
    assert_eq!(FACT_REFRESH_GATE_REFUSAL, "fact refresh rejected by audit gate");
    assert!(text.starts_with(&format!("{FACT_REFRESH_GATE_REFUSAL}: ")));
    assert_eq!(store.get_kg_fact("fact-old").unwrap().unwrap().extractor_model_version, "r1");
}

#[test]
fn regrade_gate_refusal_is_invalid_content() {
    let store = published_store();
    // The source is public; the fact is accepted (state 3, trust 3) and stored
    // secret and public. Raising the source's trust raw to 5 tightens it; the
    // demoted fact keeps the stricter of each field, so it stays secret and
    // public, which I-22 refuses.
    let rows = store.storage().unwrap().row_store();
    let source = store.get_drawer(SOURCE).unwrap().unwrap().adjective_bitmap;
    rows.update("drawers",
        BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap((source & !(63 << 12)) | (32 << 12)))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(SOURCE.into()))).unwrap();
    let fact = store.get_kg_fact("fact-old").unwrap().unwrap().adjective_bitmap;
    let accepted = (fact & !(63 | (63 << 6) | (63 << 12) | (63 << 18))) | 3 | (48 << 6) | (32 << 12) | (3 << 18);
    rows.update("kg_facts",
        BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap(accepted))]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text("fact-old".into()))).unwrap();
    let before = store.get_drawer(SOURCE).unwrap().unwrap().adjective_bitmap;
    let result = store.mutate_adjective(SOURCE, (before & !(63 << 18)) | (5 << 18), "tester", None, NOW + 60);
    assert!(matches!(result, Err(LocusKitError::InvalidContent(ref text)) if text.starts_with("fact re-grade rejected for fact-old:")), "{result:?}");
    assert_eq!(store.get_drawer(SOURCE).unwrap().unwrap().adjective_bitmap, before);
}

#[test]
fn parity_field_write_gate_refusal() {
    let mut failures = Vec::new();
    for (column, prefix) in [
        ("adjective", "adjective mutation rejected by gate: "),
        ("operational", "operational mutation rejected by gate: "),
        ("provenance", "provenance mutation rejected by gate: "),
    ] {
        let store = published_store();
        let result = if column == "adjective" {
            let source = store.get_drawer(SOURCE).unwrap().unwrap();
            plant_forbidden(&store, "drawers", SOURCE, source.adjective_bitmap);
            let forbidden = store.get_drawer(SOURCE).unwrap().unwrap().adjective_bitmap;
            store.mutate_adjective(SOURCE, forbidden, "tester", None, NOW + 60)
        } else {
            store.mutate_state(SOURCE, State::Withdrawn, RowVerb::Retract, "tester", None, NOW + 30).unwrap();
            match column {
                "operational" => store.mutate_operational(SOURCE, 0, "tester", None, NOW + 60),
                _ => store.mutate_provenance(SOURCE, 0, "tester", None, NOW + 60),
            }
        };
        if !matches!(result, Err(LocusKitError::InvalidContent(ref text)) if text.starts_with(prefix)) {
            failures.push(format!("{column}: {result:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("; "));
}

#[test]
fn parity_guarded_reanchor_validation_refusal() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let mut source = Drawer::new(SOURCE, CONTENT, "00000000-0000-4000-8000-000000000001", "bilby", NOW, "test-v1");
    source.udc_code = "001".into();
    store.add_drawer(&source, NOW).unwrap();
    let before = store.audit_events_for_row(SOURCE).unwrap().len();
    let result = estate.reanchor_anchor_if(SOURCE, LatticeAnchor::udc("002"), "tester", "test", NOW + 60, &|_, _| Ok(false));
    assert_eq!(store.get_drawer(SOURCE).unwrap().unwrap().udc_code, "001");
    assert_eq!(store.audit_events_for_row(SOURCE).unwrap().len(), before);
    assert!(matches!(result, Err(LocusKitError::InvalidContent(ref text))
        if text == "reanchor source or accepted result changed"), "{result:?}");
}

#[test]
fn parity_guarded_reanchor_missing_drawer() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(store, OwnerCredentials::new("owner"), None).unwrap();
    let result = estate.reanchor_anchor_if(SOURCE, LatticeAnchor::udc("002"), "tester", "test", NOW + 60, &|_, _| Ok(true));
    assert!(matches!(result, Err(LocusKitError::DrawerNotFound { ref id }) if id == SOURCE), "{result:?}");
}

#[test]
fn guarded_reanchor_gate_refusal_is_invalid_content() {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
    let mut source = Drawer::new(SOURCE, CONTENT, "00000000-0000-4000-8000-000000000001", "bilby", NOW, "test-v1");
    source.udc_code = "001".into();
    store.add_drawer(&source, NOW).unwrap();
    plant_forbidden(&store, "drawers", SOURCE, source.adjective_bitmap);
    let result = estate.reanchor_anchor_if(SOURCE, LatticeAnchor::udc("002"), "tester", "test", NOW + 60, &|_, _| Ok(true));
    assert!(matches!(result, Err(LocusKitError::InvalidContent(ref text)) if text.starts_with("reanchor rejected by gate: ")), "{result:?}");
    assert_eq!(store.get_drawer(SOURCE).unwrap().unwrap().udc_code, "001");
}
