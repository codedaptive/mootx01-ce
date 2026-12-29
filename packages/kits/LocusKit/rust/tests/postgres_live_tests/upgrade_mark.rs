// codechi:test rit
//! The upgrade's source-less mark, live. One behaviour's test with the
//! planted-fact fixtures only it uses, kept in one file under 300 lines.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_postgres::PostgresDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::fact_source_regrade::{backfill_lax, LaxRepair, UPGRADE_ACTOR, VERB};
use locus_kit::kg_fact::KGFact;
use persistence_kit::{row_key_derivation, Column, Storage, StoragePredicate, TypedValue};
use substrate_types::RowState;
use uuid::Uuid;
use super::support::{NOW, RequiredSwitchDecision, required_switch_decision};

// ---------------------------------------------------------------------------
// The upgrade's source-less mark, live. A missing URL fails only when required.
// ---------------------------------------------------------------------------

/// The `now` the upgrade stamps its events with. `backfill_lax` takes it as a
/// parameter, so the engine never reads a clock.
const UPGRADE_NOW_MS: i64 = 1_800_000_000_000;

/// Bit 36, the per-field mark the upgrade sets (`KGFact::ACCESS_FLOOR_PER_FIELD_FLAG`).
const PER_FIELD_MARK: i64 = KGFact::ACCESS_FLOOR_PER_FIELD_FLAG;
/// Bit 17, the recorded-floor flag (`KGFact::ACCESS_FLOOR_RECORDED_FLAG`).
const RECORDED_FLOOR: i64 = KGFact::ACCESS_FLOOR_RECORDED_FLAG;
/// High bits the upgrade does not name: adjective bit 40, provenance bit 41 and
/// operational bit 45. The mark must carry each one through the row unchanged.
const HIGH_ADJECTIVE_BIT: i64 = 1 << 40;
const HIGH_PROVENANCE_BIT: i64 = 1 << 41;
const HIGH_OPERATIONAL_BIT: i64 = 1 << 45;
/// The review flags a fact carries before the upgrade: the provisional bit 15
/// and an extraction axis (bits 10-12).
const REVIEW_BITS: i64 = KGFact::PROVISIONAL_MASK | (6 << 10);

/// The access fields of an adjective in adjective layout: sensitivity bits
/// 6-11, exportability bits 12-17, trust bits 18-23. A stored floor holds the
/// same fields shifted by `KGFact::ACCESS_FLOOR_SHIFT`, at operational bits 18-35.
fn access(sensitivity: i64, exportability: i64, trust: i64) -> i64 {
    (sensitivity << 6) | (exportability << 12) | (trust << 18)
}

/// The adjective of a planted fact: a covered state (0 active, 1 pending,
/// 2 contested), sensitivity elevated (16), exportability private (0), trust
/// raw 2 (below canonical), and the high bit 40.
fn stored_adjective(state: i64) -> i64 {
    state | access(16, 0, 2) | HIGH_ADJECTIVE_BIT
}

/// The operational bitmap of a planted fact before the upgrade: the review
/// flags, bit 45, the recorded floor (bit 17) holding `floor`, and bit 36 clear.
fn stored_operational(floor: i64) -> i64 {
    REVIEW_BITS | HIGH_OPERATIONAL_BIT | RECORDED_FLOOR | (floor << KGFact::ACCESS_FLOOR_SHIFT)
}

/// One source-less whole floor the upgrade must mark.
struct Planted {
    id: String,
    /// `sourceDrawerID`: empty, or a fresh UUID that names no drawer.
    source: String,
    /// The adjective state raw: 0 active, 1 pending or 2 contested.
    state: i64,
    /// The stored floor's access fields, as `access` builds them.
    floor: i64,
}

/// The six facts: each covered state under an empty source and under a drawer
/// id that names no drawer. Four hold the base floor (sensitivity elevated,
/// exportability private, trust raw 0). One holds a private-only floor, whose
/// other two fields sit at their laxest values. One holds undeclared raws
/// (sensitivity 5, exportability 1, trust 63), which the mark must keep as
/// stored rather than decode or clamp.
fn planted_facts() -> Vec<Planted> {
    let base = access(16, 0, 0);
    let private_only = access(0, 0, 0);
    let undeclared = access(5, 1, 63);
    let planted = |state: RowState, source: String, floor: i64| Planted {
        id: Uuid::new_v4().to_string(),
        source,
        state: state as i64,
        floor,
    };
    vec![
        planted(RowState::Active, String::new(), base),
        planted(RowState::Pending, String::new(), private_only),
        planted(RowState::Contested, String::new(), base),
        planted(RowState::Active, Uuid::new_v4().to_string(), base),
        planted(RowState::Pending, Uuid::new_v4().to_string(), undeclared),
        planted(RowState::Contested, Uuid::new_v4().to_string(), base),
    ]
}

/// The predicate that selects one `kg_facts` row by its stored id. It is the
/// same predicate the upgrade's own write uses.
fn fact_id(id: &str) -> StoragePredicate {
    StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.to_string()))
}

/// Files `planted` through the estate, then stores its three bitmaps as a row
/// written before the mark existed holds them. Filing strips the floor bits, so
/// the stored form is set by a raw row update.
fn plant(estate: &Estate, storage: &dyn Storage, planted: &Planted) {
    let mut fact = KGFact::new(planted.id.clone(), "subject".into(), "predicate".into(), planted.id.clone(),
        planted.source.clone(), NOW);
    fact.adjective_bitmap = planted.state | access(16, 0, 2);
    estate.add_kg_fact(&fact).expect("file the fact");
    let stored = storage.row_store().update("kg_facts", BTreeMap::from([
        ("adjectiveBitmap".to_string(), TypedValue::Bitmap(stored_adjective(planted.state))),
        ("operationalBitmap".to_string(), TypedValue::Bitmap(stored_operational(planted.floor))),
        ("provenanceBitmap".to_string(), TypedValue::Bitmap(HIGH_PROVENANCE_BIT)),
    ]), &fact_id(&planted.id)).expect("store the planted bitmaps");
    assert_eq!(stored, 1, "{}: one fact row holds the planted bitmaps", planted.id);
}

/// Every `kg_facts` row of the shared database by id, without the generated
/// `g_` columns: the schema derives those from the stored columns.
fn fact_rows(storage: &dyn Storage) -> BTreeMap<String, BTreeMap<String, TypedValue>> {
    storage.row_store()
        .query("kg_facts", None, &[], None, None)
        .expect("read kg_facts")
        .into_iter()
        .map(|row| {
            let mut values = row.values;
            values.retain(|column, _| !column.starts_with("g_"));
            let id = match values.get("id") {
                Some(TypedValue::Text(id)) => id.clone(),
                other => panic!("a kg_facts row without a text id: {other:?}"),
            };
            (id, values)
        })
        .collect()
}

/// The whole audit log in HLC order. On PostgreSQL a limit above `i64::MAX`
/// means no LIMIT clause, so this reads every event.
fn audit_log_all(storage: &dyn Storage) -> Vec<persistence_kit::AuditEvent> {
    storage.audit_log().iterate(None, None, usize::MAX).expect("read the audit log")
}

/// The substrate audit events of one row, in HLC order.
fn row_events(store: &PostgresDrawerStore, id: &str) -> Vec<substrate_lib::verbs::AuditEvent> {
    let key = row_key_derivation::deterministic_row_key(id).to_string();
    store.audit_events_for_row(&key).expect("audit events for row")
}

/// One column of a stored row, which must be a bitmap.
fn bits(row: &BTreeMap<String, TypedValue>, column: &str) -> i64 {
    match row.get(column) {
        Some(TypedValue::Bitmap(value)) | Some(TypedValue::Int(value)) => *value,
        other => panic!("{column}: expected a bitmap, found {other:?}"),
    }
}

/// The bitmap triple (adjective, operational, provenance) of a stored row.
fn triple(row: &BTreeMap<String, TypedValue>) -> (i64, i64, i64) {
    (bits(row, "adjectiveBitmap"), bits(row, "operationalBitmap"), bits(row, "provenanceBitmap"))
}

/// A stored row without its operational bitmap.
fn without_operational(row: &BTreeMap<String, TypedValue>) -> BTreeMap<String, TypedValue> {
    let mut rest = row.clone();
    rest.remove("operationalBitmap");
    rest
}

/// The anchor a source-less mark records: a udc and a qid that are both empty.
fn no_source_anchor() -> substrate_lib::verbs::LatticeAnchor {
    substrate_lib::verbs::LatticeAnchor::udc_qid("", "")
}

/// The reason the mark records for a fact whose `sourceDrawerID` is `source`.
/// An empty source prints as nothing between the colon and the parenthesis.
fn mark_reason(source: &str) -> String {
    format!("stored whole access floor marked per field without a source (sourceDrawerID: {source})")
}

/// Deletes the case's `kg_facts` rows when it ends, on pass and on panic. A row
/// left unmarked would be found, and counted, by the next run's upgrade. Only
/// the unique ids this case filed are deleted. Audit events are append-only and
/// stay; they are keyed by this case's unique ids.
struct FixtureRows {
    storage: Arc<dyn Storage>,
    ids: Vec<String>,
}

impl Drop for FixtureRows {
    fn drop(&mut self) {
        for id in &self.ids {
            if let Err(error) = self.storage.row_store().delete("kg_facts", &fact_id(id)) {
                eprintln!("live_upgrade_marks_source_less_whole_floors_once: fixture row {id} not deleted: {error:?}");
            }
        }
    }
}

/// The upgrade's source-less mark on a live PostgreSQL estate, through the
/// public `backfill_lax`. Six facts hold a stored whole floor with no source
/// held: each covered state, under an empty source and under a drawer id that
/// names no drawer. The first run marks each one. Bit 36 is the only operational
/// bit that changes, every other stored column is unchanged, and each fact gains
/// one `regradeFromSource` event under the upgrade's actor. The run appends six
/// audit events and no other. The second run writes and counts nothing.
///
/// The shared database holds no other fact this run may touch: the first run's
/// unchanged-rows check would name one. The process lock keeps the other live
/// cases out of the audit-log window, and the fixture rows are deleted on the
/// way out.
#[test]
fn live_upgrade_marks_source_less_whole_floors_once() {
    let configured_url = std::env::var("PERSISTENCEKIT_PG_URL").ok();
    let required = std::env::var("POSTGRES_TEST_REQUIRED").ok();
    let url = match required_switch_decision(configured_url.as_deref(), required.as_deref()) {
        RequiredSwitchDecision::Run(url) => url,
        RequiredSwitchDecision::Fail => panic!("PERSISTENCEKIT_PG_URL is unset or empty while POSTGRES_TEST_REQUIRED is 1: live_upgrade_marks_source_less_whole_floors_once requires a scratch PostgreSQL server"),
        RequiredSwitchDecision::Skip => {
            eprintln!("postgres_live_tests: SKIPPED live_upgrade_marks_source_less_whole_floors_once: live upgrade was not proven because PERSISTENCEKIT_PG_URL is unset or empty and POSTGRES_TEST_REQUIRED is not 1");
            return;
        }
    };
    let _serial = crate::serial::global_lock();
    let store = Arc::new(PostgresDrawerStore::from_connection_string(&url, NOW, None).expect("store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None)
        .expect("estate");
    let storage = store.storage().expect("the PostgreSQL store exposes its storage");

    let planted = planted_facts();
    let ids: Vec<String> = planted.iter().map(|fact| fact.id.clone()).collect();
    // Armed before anything is filed, so a failure part-way through still
    // deletes the rows already filed.
    let _cleanup = FixtureRows { storage: storage.clone(), ids: ids.clone() };
    for fact in &planted {
        plant(&estate, storage.as_ref(), fact);
    }
    let planted_ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let rows_before = fact_rows(storage.as_ref());
    let events_before: BTreeMap<String, usize> =
        ids.iter().map(|id| (id.clone(), row_events(&store, id).len())).collect();
    let audit_before = audit_log_all(storage.as_ref()).len();

    let first = backfill_lax(storage.as_ref(), UPGRADE_NOW_MS).expect("first upgrade run");
    let rows_after = fact_rows(storage.as_ref());

    // Nothing outside the six planted rows may change.
    let mut others = BTreeSet::new();
    for id in rows_before.keys().chain(rows_after.keys()) {
        if !planted_ids.contains(id.as_str()) && rows_before.get(id) != rows_after.get(id) {
            others.insert(id.clone());
        }
    }
    assert!(others.is_empty(), "the upgrade changed facts this case did not plant: {others:?}");
    assert_eq!(first, LaxRepair { regraded: 6, fell_back: 0, trail_cleared: 0, trail_cleared_fields: 0 },
        "each mark is one written fact; no floor was read today or cleared by a trail");

    let mut stamps = HashSet::new();
    for fact in &planted {
        let before = &rows_before[fact.id.as_str()];
        let after = &rows_after[fact.id.as_str()];
        let (adjective, operational, provenance) = triple(before);
        assert_eq!(without_operational(after), without_operational(before),
            "{}: every stored column but the operational bitmap is unchanged", fact.id);
        assert_eq!(bits(after, "operationalBitmap"), operational | PER_FIELD_MARK,
            "{}: bit 36 is the only operational bit written", fact.id);
        assert_eq!(KGFact::access_floor_of(bits(after, "operationalBitmap")), KGFact::access_floor_of(operational),
            "{}: the stored floor is kept as stored", fact.id);

        let events = row_events(&store, &fact.id);
        assert_eq!(events.len(), events_before[&fact.id] + 1, "{}: one event appended", fact.id);
        let regrades: Vec<_> = events.iter().filter(|event| event.verb == VERB).collect();
        assert_eq!(regrades.len(), 1, "{}: one regradeFromSource event", fact.id);
        let event = regrades[0];
        assert_eq!(event.actor, UPGRADE_ACTOR, "{}: the upgrade's actor", fact.id);
        assert_eq!(event.row_id.0, row_key_derivation::deterministic_row_key(&fact.id).as_u128(),
            "{}: the fact's row key", fact.id);
        assert_eq!(event.before_bitmaps, Some((adjective, operational, provenance)),
            "{}: before is the stored row", fact.id);
        assert_eq!(event.after_bitmaps, (adjective, operational | PER_FIELD_MARK, provenance),
            "{}: after is the stored row with bit 36", fact.id);
        assert_eq!(event.before_lattice_anchor, Some(no_source_anchor()), "{}: the no-source anchor before", fact.id);
        assert_eq!(event.after_lattice_anchor, no_source_anchor(), "{}: the no-source anchor after", fact.id);
        assert_eq!(event.reason.as_deref(), Some(mark_reason(&fact.source).as_str()), "{}: the reason, exactly", fact.id);
        stamps.insert((event.hlc.physical_time, event.hlc.logical_count, event.hlc.node_id));
    }
    assert_eq!(stamps.len(), planted.len(), "each mark has its own HLC");

    let audit_after = audit_log_all(storage.as_ref());
    assert_eq!(audit_after.len(), audit_before + planted.len(),
        "the run appends one audit event per mark and no other");

    let second = backfill_lax(storage.as_ref(), UPGRADE_NOW_MS).expect("second upgrade run");
    assert_eq!(second, LaxRepair::default(), "a second run counts nothing");
    assert_eq!(fact_rows(storage.as_ref()), rows_after, "a second run writes no row");
    assert_eq!(audit_log_all(storage.as_ref()).len(), audit_after.len(),
        "a second run appends no audit event");

    eprintln!("live_upgrade_marks_source_less_whole_floors_once: ran on PostgreSQL: 6 persisted rows marked, 6 events, second run 0 writes");
}
