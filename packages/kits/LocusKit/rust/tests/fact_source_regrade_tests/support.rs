//! Setup shared by the source re-grade tests: the fixture, row and event readers,
//! fact ids and access constants, and the filing, delivery and planting helpers.
//! One support file serves the whole folder, so it runs past 150 lines.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::{AdjectiveExportability, AdjectiveSensitivity, Trust};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::fact_source_regrade::{DEMOTION_VERB, VERB};
use locus_kit::frames::{CaptureFrame, MutationKind};
use locus_kit::inbound_sync::InboundSyncStorage;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use substrate_types::RowState;
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_790_000_000_000;
/// The instant (epoch ms) of every source correction: after `NOW` and every
/// `NOW`-relative write, and before the `1_800_000_000_000` the repairs run at.
pub(super) const MUTATE_NOW: i64 = 1_797_000_000_000;
pub(super) const ACTIVE: &str = "00000000-0000-4000-8000-00000000f001";
pub(super) const REVIEW: &str = "00000000-0000-4000-8000-00000000f002";
pub(super) const CONTESTED: &str = "00000000-0000-4000-8000-00000000f003";
pub(super) const WITHDRAWN: &str = "00000000-0000-4000-8000-00000000f004";
pub(super) const OTHER_FACT: &str = "00000000-0000-4000-8000-00000000f005";
pub(super) const PENDING: &str = "00000000-0000-4000-8000-00000000f00d";
pub(super) const REGRADED: [&str; 4] = [ACTIVE, REVIEW, PENDING, CONTESTED];
pub(super) const UNTOUCHED: [&str; 2] = [WITHDRAWN, OTHER_FACT];
/// Operational bits a re-grade must never touch: review bit 15 (provisional)
/// and an extraction axis.
pub(super) const REVIEW_BITS: i64 = KGFact::PROVISIONAL_MASK | (6 << 10);

/// The estate, store and storage hold SQLite connections, so they are declared
/// before `_scratch`, the directory they live in. Fields drop in declaration
/// order: the connections close before the directory is deleted.
pub(super) struct Fixture {
    pub(super) estate: Estate,
    pub(super) store: Arc<SqliteDrawerStore>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) source: Drawer,
    pub(super) _scratch: ScratchDir,
}

/// One estate, a source and another drawer, and six facts: `ACTIVE`,
/// `REVIEW` (bit 15), `PENDING` (state raw 1) and `CONTESTED` (state raw 2)
/// of the source; `WITHDRAWN` (state raw 18) of the source; `OTHER_FACT` of
/// the other drawer. Each fact carries its drawer's adjective bitmap as filed.
pub(super) fn fixture() -> Fixture { fixture_named("a") }
pub(super) fn fixture_named(label: &str) -> Fixture {
    let scratch = ScratchDir::new("regrade");
    let db_path = scratch.file(&format!("locus_regrade_{label}.sqlite"));
    let store = Arc::new(SqliteDrawerStore::from_path(&db_path, NOW, None, 5.0).expect("sqlite store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("test-owner"), None).expect("estate");
    let capture = |content: &str| estate.capture(CaptureFrame::new(content, CaptureChannel::Typed, "regrade",
        LatticeAnchor::udc("004"), "test-agent", "test-v1"), NOW).expect("capture");
    let source = capture("Jacke works at Kohler.");
    let other = capture("Maya lives in Lyon.");
    let add = |id: &str, drawer: &Drawer, state: i64, operational: i64| {
        let mut fact = KGFact::new(id.into(), "s".into(), "p".into(), id.into(), drawer.id.clone(), NOW);
        fact.adjective_bitmap = (drawer.adjective_bitmap & !63) | state;
        fact.operational_bitmap = operational;
        estate.add_kg_fact(&fact).expect("add fact");
    };
    add(ACTIVE, &source, 0, 0);
    add(REVIEW, &source, 0, REVIEW_BITS);
    add(PENDING, &source, RowState::Pending as i64, 0);
    add(CONTESTED, &source, RowState::Contested as i64, 0);
    add(WITHDRAWN, &source, RowState::Withdrawn as i64, 0);
    add(OTHER_FACT, &other, 0, 0);
    let storage = store.storage().expect("storage");
    Fixture { estate, store, storage, source, _scratch: scratch }
}

pub(super) fn row(storage: &Arc<dyn Storage>, table: &str, id: &str) -> BTreeMap<String, TypedValue> {
    storage.row_store()
        .query(table, Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))), &[], Some(1), None)
        .unwrap().remove(0).values
}

pub(super) fn bits(row: &BTreeMap<String, TypedValue>, column: &str) -> i64 {
    match row.get(column) { Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v, _ => 0 }
}

pub(super) fn events(f: &Fixture, id: &str) -> Vec<substrate_lib::verbs::AuditEvent> {
    let key = row_key_derivation::deterministic_row_key(id).to_string();
    f.store.audit_events_for_row(&key).expect("audit events")
}

pub(super) fn regrade_events(f: &Fixture, id: &str) -> Vec<substrate_lib::verbs::AuditEvent> {
    events(f, id).into_iter().filter(|e| e.verb == VERB).collect()
}

pub(super) const ACCESS: i64 = locus_kit::fact_source_regrade::ACCESS_MASK;

/// The stored row of `id`, as a sync record (no generated columns).
pub(super) fn record(storage: &Arc<dyn Storage>, table: &str, id: &str) -> BTreeMap<String, TypedValue> {
    let mut values = row(storage, table, id);
    values.retain(|key, _| !key.starts_with("g_"));
    values
}

pub(super) const ACCEPTED: &str = "00000000-0000-4000-8000-00000000f006";

/// Files an accepted (raw 3) fact of the fixture's source carrying the
/// source's stored adjective bitmap, as filing copies it.
pub(super) fn add_accepted(f: &Fixture, id: &str) -> i64 {
    let source = row(&f.storage, "drawers", &f.source.id);
    let mut fact = KGFact::new(id.into(), "s".into(), "p".into(), "o".into(), f.source.id.clone(), NOW);
    fact.adjective_bitmap = (bits(&source, "adjectiveBitmap") & !63) | RowState::Accepted as i64;
    f.estate.add_kg_fact(&fact).unwrap();
    fact.adjective_bitmap
}

pub(super) fn demotion_events(f: &Fixture, id: &str) -> Vec<substrate_lib::verbs::AuditEvent> {
    events(f, id).into_iter().filter(|e| e.verb == DEMOTION_VERB).collect()
}

pub(super) const CONTESTED_RAW: i64 = RowState::Contested as i64;

/// The anchor a fact's events record: its source's udc and QID.
pub(super) fn source_anchor(source: &BTreeMap<String, TypedValue>) -> substrate_lib::verbs::LatticeAnchor {
    let text = |column: &str| match source.get(column) { Some(TypedValue::Text(s)) => s.clone(), _ => String::new() };
    substrate_lib::verbs::LatticeAnchor::udc_qid(&text("udcCode"), &text("wikidataQID"))
}

/// The estate UUID of the pinned content-id vector. The Swift twin pins the
/// same literal.
pub(super) const VECTOR_ESTATE: &str = "6f1c1a2e-3b4d-4e5f-8a9b-0c1d2e3f4a5b";

/// The bitmap triple (adjective, operational, provenance) of a stored fact row.
pub(super) fn fact_triple(row: &BTreeMap<String, TypedValue>) -> (i64, i64, i64) {
    (bits(row, "adjectiveBitmap"), bits(row, "operationalBitmap"), bits(row, "provenanceBitmap"))
}

pub(super) const SECRET: &str = "00000000-0000-4000-8000-00000000f010";
pub(super) const OPEN: &str = "00000000-0000-4000-8000-00000000f011";

/// `adjective` with each named access field replaced: sensitivity bits 6-11,
/// exportability 12-17, trust 18-23 (cookbook §2.3).
pub(super) fn with(adjective: i64, sensitivity: Option<i64>, exportability: Option<i64>, trust: Option<i64>) -> i64 {
    let mut out = adjective;
    if let Some(v) = sensitivity { out = (out & !(63 << 6)) | (v << 6); }
    if let Some(v) = exportability { out = (out & !(63 << 12)) | (v << 12); }
    if let Some(v) = trust { out = (out & !(63 << 18)) | (v << 18); }
    out
}

/// Files a fact of the fixture's source carrying `adjective`.
pub(super) fn file(f: &Fixture, id: &str, adjective: i64, operational: i64) {
    let mut fact = KGFact::new(id.into(), "s".into(), "p".into(), id.into(), f.source.id.clone(), NOW);
    fact.adjective_bitmap = adjective;
    fact.operational_bitmap = operational;
    f.estate.add_kg_fact(&fact).unwrap();
}

/// Delivers the fixture source's stored drawer row with `adjective` through the
/// inbound seam, as a peer's re-grade of the source arrives.
pub(super) fn deliver_source(f: &Fixture, adjective: i64) {
    let mut drawer = record(&f.storage, "drawers", &f.source.id);
    drawer.insert("adjectiveBitmap".into(), TypedValue::Bitmap(adjective));
    InboundSyncStorage::new(f.storage.clone(), crate::support::fixed_clock::fixed_clock()).row_store().upsert_sync("drawers", drawer, &["id".into()]).unwrap();
}

/// Re-grades the fixture's source to `adjective`, on this device through the
/// correction verbs, or from a peer through the inbound seam.
pub(super) fn regrade_source(f: &Fixture, path: &str, adjective: i64) {
    if path != "local" { return deliver_source(f, adjective); }
    let held = bits(&row(&f.storage, "drawers", &f.source.id), "adjectiveBitmap");
    if (held >> 6) & 63 != (adjective >> 6) & 63 {
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectSensitivity(AdjectiveSensitivity::from_raw((adjective >> 6) & 63)), None, MUTATE_NOW).unwrap();
    }
    if (held >> 12) & 63 != (adjective >> 12) & 63 {
        let exportability = if (adjective >> 12) & 63 == 32 { AdjectiveExportability::Public } else { AdjectiveExportability::Private };
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectExportability(exportability), None, MUTATE_NOW).unwrap();
    }
    if (held >> 18) & 63 != (adjective >> 18) & 63 {
        f.estate.mutate_at(&f.source.id, MutationKind::CorrectTrust(Trust::from_raw((adjective >> 18) & 63)), None, MUTATE_NOW).unwrap();
    }
}

/// Files a fact of the fixture's source carrying `adjective`, filed at
/// `filed_ms`.
pub(super) fn file_at(f: &Fixture, id: &str, adjective: i64, filed_ms: i64) {
    let mut fact = KGFact::new(id.into(), "s".into(), "p".into(), id.into(), f.source.id.clone(), filed_ms);
    fact.adjective_bitmap = adjective;
    f.estate.add_kg_fact(&fact).unwrap();
}

/// The physical time (ms) of the fixture source's last audit event. The store
/// stamps a capture at `NOW` and a correction at `MUTATE_NOW`, so a fact filed
/// after this is filed after the whole trail.
pub(super) fn trail_end(f: &Fixture) -> i64 {
    f.storage.audit_log().events_for_row(row_key_derivation::deterministic_row_key(&f.source.id)).unwrap()
        .iter().map(|event| event.hlc.physical_time).max().unwrap()
}

/// Writes the fixture source's adjective as a source change: the row
/// and one access-changing audit event at physical time `at_ms`, and no
/// cascade to its facts.
pub(super) fn stage_source_change(f: &Fixture, drawer_id: &str, adjective: i64, at_ms: i64) {
    let held = row(&f.storage, "drawers", drawer_id);
    let (prior, operational, provenance) = (bits(&held, "adjectiveBitmap"), bits(&held, "operationalBitmap"), bits(&held, "provenance"));
    f.storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer_id.to_string()))).unwrap();
    plant_event(f, drawer_id, Some(prior), adjective, operational, provenance, at_ms);
}

/// Appends one drawer audit event as a peer's replication would deliver it:
/// stored as sent, nothing checked.
pub(super) fn plant_event(f: &Fixture, drawer_id: &str, before: Option<i64>, after: i64, operational: i64, provenance: i64, at_ms: i64) {
    f.storage.audit_log().append(AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id: row_key_derivation::deterministic_row_key(drawer_id),
        hlc: substrate_types::hlc::HLC::new(at_ms, 0, 7),
        verb: if before.is_some() { "mutate".into() } else { "capture".into() },
        before_adjective: before,
        before_operational: before.map(|_| operational),
        before_provenance: before.map(|_| provenance),
        after_adjective: after,
        after_operational: operational,
        after_provenance: provenance,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "test".into(),
        reason: None,
    }).unwrap();
}

/// A drawer id that names no drawer: a fact filed under it has no source to read.
pub(super) const MISSING_DRAWER: &str = "00000000-0000-4000-8000-00000000dead";
/// The empty `sourceDrawerID` of a fact with no source.
pub(super) const NO_SOURCE: &str = "";
/// Operational bit 36, the per-field mark (`KGFact::ACCESS_FLOOR_PER_FIELD_FLAG`).
pub(super) const PER_FIELD_MARK: i64 = KGFact::ACCESS_FLOOR_PER_FIELD_FLAG;
/// Pending as an adjective state (raw 1).
pub(super) const PENDING_RAW: i64 = RowState::Pending as i64;
/// The access a covered fact is filed with, in adjective layout: sensitivity
/// elevated (raw 16), exportability private (raw 0), trust derived (raw 4).
pub(super) const FILED_ACCESS: i64 = (16 << 6) | (4 << 18);
/// Secret sensitivity with public exportability: the pair I-22 forbids in a
/// fact's access. No current writer records it (`recording_floor` keeps I-22),
/// so it stands for a stored floor that the mark keeps exactly as stored.
pub(super) const FORBIDDEN_FLOOR_ACCESS: i64 = (48 << 6) | (32 << 12) | (4 << 18);

pub(super) const MARK_ACTIVE: &str = "00000000-0000-4000-8000-00000000f1a1";
pub(super) const MARK_PENDING_MISSING: &str = "00000000-0000-4000-8000-00000000f1a5";
/// A fact whose source is the fixture's drawer, so the repair derives it.
pub(super) const HELD_FLOOR: &str = "00000000-0000-4000-8000-00000000f1c1";

/// The whole floor an unmarked fact holds: bit 17 set, bit 36 clear, and `access`
/// (adjective layout, bits 6-23) stored at operational bits 18-35.
pub(super) fn whole_floor(access: i64) -> i64 {
    KGFact::ACCESS_FLOOR_RECORDED_FLAG | (access << KGFact::ACCESS_FLOOR_SHIFT)
}

/// Files fact `id` under `source`, then stores its three bitmaps as given.
/// `add_kg_fact` refuses an adjective I-22 forbids and strips the floor bits, so
/// the stored form is set by a raw row update: the shape of a row the store does
/// not write itself.
pub(super) fn plant_fact(f: &Fixture, id: &str, source: &str, adjective: i64, operational: i64, provenance: i64) {
    let fact = KGFact::new(id.into(), "s".into(), "p".into(), id.into(), source.into(), NOW);
    f.estate.add_kg_fact(&fact).unwrap();
    f.storage.row_store().update("kg_facts",
        BTreeMap::from([
            ("adjectiveBitmap".to_string(), TypedValue::Bitmap(adjective)),
            ("operationalBitmap".to_string(), TypedValue::Bitmap(operational)),
            ("provenanceBitmap".to_string(), TypedValue::Bitmap(provenance)),
        ]),
        &StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(id.into()))).unwrap();
}

/// A fact to plant: its id, its `sourceDrawerID` and its three stored bitmaps.
pub(super) struct Planted {
    pub(super) id: &'static str,
    pub(super) source: &'static str,
    pub(super) adjective: i64,
    pub(super) operational: i64,
    pub(super) provenance: i64,
}

/// The reason a mark event records for a fact whose `sourceDrawerID` is `source`.
/// An empty id prints as nothing between the colon and the closing parenthesis.
pub(super) fn mark_reason(source: &str) -> String {
    format!("stored whole access floor marked per field without a source (sourceDrawerID: {source})")
}

/// The length of the estate's audit log: every event, in HLC order.
pub(super) fn audit_len(f: &Fixture) -> usize {
    f.storage.audit_log().iterate(None, None, 10_000).unwrap().len()
}
