// codechi:test zit
//! A frozen estate reads a fact with subject, predicate and object written before freezing.

use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::kg_fact::KGFact;
use locus_kit::IdentityPosture;

const NOW: i64 = 1_790_000_000_000;

/// A frozen estate can open and read a legacy fact written before freezing.
#[test]
fn frozen_open_reads_legacy_fact() {
    let dir = ScratchDir::new("frozen-legacy-fact");
    let store = Arc::new(SqliteDrawerStore::from_path(&dir.file("estate.sqlite"), NOW, None, 5.0)
        .expect("open SQLite estate"));
    let owner = OwnerCredentials::new("frozen-owner");
    let mutable = Estate::open_with_policy(
        Arc::clone(&store) as Arc<dyn DrawerStore>, owner.clone(), IdentityPosture::Off, false,
    ).expect("open mutable estate");
    let legacy = KGFact::new(
        "frozen-legacy".into(), "Paris".into(), "capital-of".into(), "France".into(), String::new(), NOW,
    );
    store.add_kg_fact(&legacy).expect("write legacy fact");
    drop(mutable);

    let frozen = Estate::open_with_policy(
        Arc::clone(&store) as Arc<dyn DrawerStore>, owner, IdentityPosture::Off, true,
    ).expect("open frozen estate");
    assert!(frozen.all_kg_facts().unwrap().iter().any(|fact| fact.id == legacy.id),
        "frozen estate must read the legacy fact");
}
