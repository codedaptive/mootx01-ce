//! The floor gate's fixture: four old active facts filed under one source
//! drawer and written as a 1.1.x estate holds them, and how the gate reads each.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::kg_fact::KGFact;
use persistence_kit::storage::Storage;
use persistence_kit::{Column, StoragePredicate, StorageRow, TypedValue};

use super::support::{sqlite, Scratch};

/// The fixture clock: capture and filing stamps.
const NOW: i64 = 1_790_000_000_000;

/// Old active facts, one per row of the floor gate (see `floor_regrade`'s
/// module doc).
const EMPTY_SOURCE: &str = "00000000-0000-4000-8000-0000000f1001";
const ABSENT_SOURCE: &str = "00000000-0000-4000-8000-0000000f1002";
const ALREADY_MARKED: &str = "00000000-0000-4000-8000-0000000f1003";
const PRESENT_SOURCE: &str = "00000000-0000-4000-8000-0000000f1004";

/// A source drawer id no drawer in the estate holds.
pub(super) const MISSING_DRAWER: &str = "00000000-0000-4000-8000-00000000dead";

/// The access fields of an adjective bitmap: sensitivity (bits 6-11),
/// exportability (bits 12-17) and trust (bits 18-23). State is bits 0-5.
const ACCESS_FIELDS: i64 = (1 << 24) - (1 << 6);

/// The held access of the source-less facts: elevated sensitivity (raw 16),
/// private exportability (raw 0), derived trust (raw 4), active state (raw 0).
const HELD_ACCESS: i64 = (16 << 6) | (4 << 18);

/// The stored whole floor those facts carry, as access fields: elevated
/// sensitivity, private exportability, canonical trust (raw 3). It differs from
/// the held access, so a floor re-derived or copied from the access would show.
const STORED_FLOOR: i64 = (16 << 6) | (3 << 18);

/// The operational bitmap of a recorded floor: bit 17 set, and the floor's
/// access fields at bits 18-35 (the adjective's bits 6-23 shifted by 12).
fn recorded_floor(access: i64) -> i64 {
    KGFact::ACCESS_FLOOR_RECORDED_FLAG | ((access & ACCESS_FIELDS) << 12)
}

fn bitmap(row: &StorageRow, column: &str) -> i64 {
    match row.get(column) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        other => panic!("{column} is not a bitmap: {other:?}"),
    }
}

fn row_of(storage: &dyn Storage, table: &str, id: &str) -> StorageRow {
    storage.row_store().query(table,
        Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))), &[], Some(1), None)
        .expect("query the fixture row").into_iter().next().unwrap_or_else(|| panic!("{table} row {id} exists"))
}

/// One fixture fact as the gate reads it: its adjective and operational
/// bitmaps, its source id, and its `regradeFromSource` events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FactState {
    pub(super) adjective: i64,
    pub(super) operational: i64,
    pub(super) source: String,
    pub(super) regrade_events: usize,
}

pub(super) fn fact_state(scratch: &Scratch, id: &str) -> FactState {
    let storage = sqlite(scratch);
    locus_kit::schema::open_current(&storage, false).expect("declare the LocusKit schema");
    let row = row_of(&storage, "kg_facts", id);
    let regrade_events = storage.audit_log()
        .events_for_row(persistence_kit::row_key_derivation::deterministic_row_key(id)).expect("read the fact's trail")
        .into_iter().filter(|event| event.verb == locus_kit::fact_source_regrade::VERB).count();
    let source = match row.get("sourceDrawerID") {
        Some(TypedValue::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let state = FactState { adjective: bitmap(&row, "adjectiveBitmap"), operational: bitmap(&row, "operationalBitmap"),
        source, regrade_events };
    let _ = storage.close();
    state
}

/// Captures one source drawer and files the four fixture facts under it, then
/// writes each fact's access, floor and source directly, as a 1.1.x estate holds
/// them. Returns the fixture facts' ids.
pub(super) fn seed_floor_fixture(scratch: &Scratch) -> [&'static str; 4] {
    let path = scratch.database().display().to_string();
    let source_id = {
        let store: Arc<dyn DrawerStore> = Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0)
            .expect("setup: open the estate's drawer store"));
        let mut coordinator = EstateCoordinator::new();
        let handle = coordinator.open(store, OwnerCredentials::new("upgrade-floor-twin"), 0, 100)
            .expect("setup: open the estate");
        let frame = locus_kit::frames::CaptureFrame::new("Jacke works at Kohler.", CaptureChannel::Typed, "fixtures",
            LatticeAnchor::udc("004"), "fixture", "fixture-model");
        coordinator.capture(&handle, frame, NOW).expect("setup: capture the source drawer").id
    };
    let ids = [EMPTY_SOURCE, ABSENT_SOURCE, ALREADY_MARKED, PRESENT_SOURCE];
    {
        let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("setup: open the drawer store");
        for id in ids {
            let fact = KGFact::new(id.into(), "Jacke".into(), "knows".into(), id.into(), source_id.clone(), NOW);
            store.add_kg_fact(&fact).expect("setup: file the fact");
        }
    }
    let storage = sqlite(scratch);
    locus_kit::schema::open_current(&storage, false).expect("setup: declare the LocusKit schema");
    let source_access = bitmap(&row_of(&storage, "drawers", &source_id), "adjectiveBitmap") & !63;
    let rows: [(&str, i64, i64, &str); 4] = [
        (EMPTY_SOURCE, HELD_ACCESS, recorded_floor(STORED_FLOOR), ""),
        (ABSENT_SOURCE, HELD_ACCESS, recorded_floor(STORED_FLOOR), MISSING_DRAWER),
        (ALREADY_MARKED, HELD_ACCESS, recorded_floor(STORED_FLOOR) | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, ""),
        // Filed at its source's access, its floor recorded per field: current.
        (PRESENT_SOURCE, source_access, recorded_floor(source_access) | KGFact::ACCESS_FLOOR_PER_FIELD_FLAG, &source_id),
    ];
    for (id, adjective, operational, source) in rows {
        storage.row_store().update("kg_facts", std::collections::BTreeMap::from([
            ("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective)),
            ("operationalBitmap".to_string(), TypedValue::Bitmap(operational)),
            ("sourceDrawerID".to_string(), TypedValue::Text(source.to_string())),
        ]), &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into())))
            .expect("setup: write the fact as a 1.1.x estate holds it");
    }
    let _ = storage.close();
    ids
}
