// codechi:test rit
//! Gate for the scope-first candidate load by identity (LOCUSKIT_SPEC B-11b).
//!
//! 300 drawers filed after one drawer: the estate-wide newest-first scan (256
//! candidates) never reaches the first drawer, so a recall whose chain names
//! that drawer's id must load it as the candidate set. The id set composes
//! with the rest of the chain and matches either UUID spelling.

use std::sync::Arc;

use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::frames::CaptureFrame;

const NOW: i64 = 1_700_000_000_000;

fn frame(content: &str, wing: &str) -> CaptureFrame {
    let mut f = CaptureFrame::new(
        content, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "test-agent", "test-embed-v1");
    f.wing = Some(wing.to_string());
    f
}

#[test]
fn id_scoped_recall_loads_exactly_the_named_drawers_not_the_newest_scan() {
    let store: Arc<InMemoryDrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let storage = store.storage().expect("storage");
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None)
        .expect("estate");
    let first = estate.capture(frame("the first drawer", "alpha"), NOW).expect("first");
    let mut later = Vec::new();
    for i in 0..300i64 {
        let wing = if i % 2 == 0 { "alpha" } else { "beta" };
        later.push(estate.capture(frame(&format!("a later drawer {i}"), wing), NOW + 1 + i).expect("later"));
    }
    let unscoped = estate.recall(RecallFrame::new(vec![Filter::Unconfirmed]), NOW + 10_000).collect_all();
    assert!(!unscoped.iter().any(|d| d.id == first.id), "the bounded unscoped scan does not reach the first drawer");
    // One id, given in the other UUID spelling than the store holds.
    let scoped = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::IdIn(vec![first.id.to_uppercase()])]), NOW + 10_000)
        .collect_all();
    assert_eq!(scoped.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), vec![first.id.clone()]);
    // Two ids inside an All, composed with a wing: only the alpha one survives.
    let pair = vec![first.id.clone(), later[1].id.clone()];
    let alpha_only = estate
        .recall(RecallFrame::new(vec![Filter::All(vec![
            Filter::Unconfirmed, Filter::IdIn(pair.clone()), Filter::InWing("alpha".to_string())])]), NOW + 10_000)
        .collect_all();
    assert_eq!(alpha_only.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), vec![first.id.clone()]);
    let both = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::IdIn(pair.clone())]), NOW + 10_000)
        .collect_all();
    let mut got: Vec<String> = both.iter().map(|d| d.id.clone()).collect();
    got.sort();
    let mut want = pair.clone();
    want.sort();
    assert_eq!(got, want);
    // An empty scope admits nothing.
    let none = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::IdIn(vec![])]), NOW + 10_000)
        .collect_all();
    assert!(none.is_empty());
    // A drawer id that is not a UUID and carries uppercase letters still loads:
    // the scope is lowercased, so the load also asks for the uppercased text.
    let mut values = std::collections::BTreeMap::new();
    values.insert("id".to_string(), persistence_kit::types::TypedValue::Text("DR-FIRST-1".to_string()));
    storage
        .row_store()
        .update(
            "drawers",
            values,
            &persistence_kit::predicate::StoragePredicate::Eq(
                persistence_kit::types::Column::new("drawers", "id"),
                persistence_kit::types::TypedValue::Text(first.id.clone()),
            ),
        )
        .expect("rewrite id");
    let named = estate
        .recall(RecallFrame::new(vec![Filter::Unconfirmed, Filter::IdIn(vec!["DR-FIRST-1".to_string()])]), NOW + 10_000)
        .collect_all();
    assert_eq!(named.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), vec!["DR-FIRST-1".to_string()]);
}
