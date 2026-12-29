// codechi:test rit
//! Concurrency gate for `DrawerStoreCore::mark_fact_extraction_rejected`.
//!
//! The settle write (FACTS_EXTRACTED | FACTS_REJECTED, bits 28/29) and the
//! active-recipe check run in one `IsolationLevel::Serializable` transaction, as
//! `publish_extracted_facts` does. A concurrent `FactExtractorModelStore::activate`
//! therefore cannot land between the bitmap read and the write and OR the settle
//! bits into a stale bitmap. The model call runs off the coordinator lock
//! (DUTY_LIFECYCLE), so the transaction is what keeps the two writers apart.
//!
//! On SQLite the transaction is a real mutual-exclusion boundary: `SqliteStorage::transaction`
//! acquires the connection's `tx_coord`, so the two calls run fully before or after
//! each other (ISOLATION INVARIANT SV-01).
//!
//! The test cannot force the exact interleaving, since production has no
//! mid-transaction hook. It checks that under real threads neither call panics,
//! deadlocks or errors, and that after every round the settle bits are both set
//! or both clear, never a partial OR.

use std::sync::{Arc, Barrier};
use std::thread;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use std::collections::BTreeMap;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_700_000_000;
const PARENT: &str = "00000000-0000-4000-8000-000000000001";
const DRAWER_ID: &str = "11111111-1111-4111-8111-111111111111";
const CONTENT: &str = "Jack's birthday is June 20th.";

// Test infrastructure: a SQLite database in a per-test scratch directory.

/// A SQLite file in a per-test scratch directory. The directory is removed on
/// drop, taking the file and its `-wal` / `-shm` siblings with it, on pass and
/// on panic. `_scratch` is the last field, so it drops after `path`.
struct TempDb {
    path: String,
    _scratch: ScratchDir,
}

impl TempDb {
    fn new() -> Self {
        let scratch = ScratchDir::new("fact-race");
        let path = scratch.file("race.db");
        TempDb {
            path,
            _scratch: scratch,
        }
    }
}

fn model_row(recipe_id: &str) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: recipe_id.into(),
        provider_id: "test-provider".into(),
        model_id: "test-model".into(),
        model_version: "r1".into(),
        schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: "closure".into(),
        maximum_input_characters: 16_384,
        maximum_facts_per_source: 16,
        state_bitmap: 0,
    }
}

/// Directly clear bits 28/29 between rounds — a raw test-only write, not a
/// path any production caller takes.
fn reset_settle_bits(store: &SqliteDrawerStore) {
    let storage = store.storage().expect("sqlite storage");
    let mut values = BTreeMap::new();
    // Read-modify-write is fine here: this runs strictly between rounds,
    // never concurrently with the round it is resetting for.
    let current = store
        .get_drawer(DRAWER_ID)
        .expect("get_drawer")
        .expect("drawer exists")
        .operational_bitmap;
    let cleared = current & !(DrawerFeatureFlags::FACTS_EXTRACTED | DrawerFeatureFlags::FACTS_REJECTED);
    values.insert("operationalBitmap".into(), TypedValue::Bitmap(cleared));
    storage
        .row_store()
        .update(
            "drawers",
            values,
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(DRAWER_ID.into())),
        )
        .expect("reset settle bits");
}

#[test]
fn concurrent_activation_never_corrupts_the_settle_bits() {
    let db = TempDb::new();
    let store = Arc::new(
        SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0)
            .expect("open sqlite estate"),
    );
    let registry = FactExtractorModelStore::new(store.storage().expect("storage"));
    registry.upsert(&model_row("recipe-a")).unwrap();
    registry.upsert(&model_row("recipe-b")).unwrap();
    registry.activate("recipe-a").unwrap();

    let mut drawer = Drawer::new(DRAWER_ID, CONTENT, PARENT, "bilby", NOW, "test-v1");
    drawer.udc_code = "001".into();
    store.add_drawer(&drawer, NOW).unwrap();

    // Many rounds on real threads. The starting active recipe alternates, so both
    // "A settles while A is active" and "A settles while B just became active" occur under OS scheduling.
    for round in 0..300 {
        reset_settle_bits(&store);
        let (starting, other) = if round % 2 == 0 {
            ("recipe-a", "recipe-b")
        } else {
            ("recipe-b", "recipe-a")
        };
        registry.activate(starting).unwrap();

        let barrier = Arc::new(Barrier::new(2));

        let settle_store = Arc::clone(&store);
        let settle_barrier = Arc::clone(&barrier);
        let settle_recipe = starting.to_string();
        let settle_handle = thread::spawn(move || {
            settle_barrier.wait();
            settle_store
                .mark_fact_extraction_rejected(DRAWER_ID, CONTENT, &settle_recipe, NOW)
        });

        let activate_registry = FactExtractorModelStore::new(store.storage().expect("storage"));
        let activate_barrier = Arc::clone(&barrier);
        let activate_recipe = other.to_string();
        let activate_handle = thread::spawn(move || {
            activate_barrier.wait();
            activate_registry.activate(&activate_recipe)
        });

        let settle_result = settle_handle.join().expect("settle thread must not panic");
        let activate_result = activate_handle.join().expect("activate thread must not panic");

        assert!(settle_result.is_ok(), "mark_fact_extraction_rejected must not error under contention: {settle_result:?}");
        assert!(activate_result.is_ok(), "activate must not error under contention: {activate_result:?}");

        let after = store.get_drawer(DRAWER_ID).unwrap().unwrap();
        let extracted = after.are_facts_extracted();
        let rejected = after.are_facts_rejected();
        assert_eq!(
            extracted, rejected,
            "round {round}: bits 28/29 are written as one unit — {extracted}/{rejected} is a \
             corrupted partial state, exactly the class of bug a stale pre-transaction bitmap \
             read could produce"
        );
    }
}
