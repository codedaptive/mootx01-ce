//! Fixtures shared by the § B-8c reader-agreement tests: the scratch SQLite and in-memory estates,
//! the raw row writes and reads, the liveness (`sp4_*`) seeding helpers, and `admitted_mismatch`,
//! which compares what a reader admitted with the SPEC's set.
//! Over 150 lines: the folder's one support file; most helpers in it are used by two or more test files.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;
use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::LatticeAnchor;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::fact_enumeration::FactCanonicalValueStore;
use locus_kit::filter::Filter;
use locus_kit::filter::RecallFrame;
use locus_kit::frames::CaptureFrame;
use locus_kit::kg_fact::KGFact;
use persistence_kit::*;
use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_790_000_000_000;

/// Catalog the fact query path accepts. Copied from `p11_fact_query_tests/support.rs`.
pub(super) const CATALOG: &str = "fact-shapes-development-v1";
pub(super) const CATALOG_DIGEST: &str = "900f625b178df6bdc6268a4fc066ab50ef2ff6d6acc69ec19e95ded1b4f989ec";

/// Every raw a 6-bit adjective field can hold. The fixtures sweep all of them.
pub(super) const RAW_RANGE: std::ops::RangeInclusive<i64> = 0..=63;

/// A scratch SQLite estate. `store` and `storage` are declared before `_scratch`,
/// and fields drop in declaration order, so the connections close before the
/// directory and its SQLite siblings are removed. `store` is kept for the trait
/// reads `Estate` does not expose (the debt and holder batches).
pub(super) struct Fixture {
    pub(super) estate: Estate,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) store: Arc<dyn DrawerStore>,
    _scratch: ScratchDir,
}

pub(super) fn fixture() -> Fixture {
    let scratch = ScratchDir::new("r122-reader");
    let db_path = scratch.file("r122.sqlite");
    let store = Arc::new(SqliteDrawerStore::from_path(&db_path, NOW, None, 5.0).expect("sqlite store"));
    let estate = Estate::create(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("r122-owner"), None)
        .expect("estate");
    let storage = store.storage().expect("storage");
    Fixture { estate, storage, store: store as Arc<dyn DrawerStore>, _scratch: scratch }
}

/// Captures one drawer with `content` at time `at` and returns its id.
pub(super) fn capture(f: &Fixture, content: &str, at: i64) -> String {
    f.estate
        .capture(
            CaptureFrame::new(content, CaptureChannel::Typed, "r122", LatticeAnchor::udc("004"), "test-agent", "test-v1"),
            at,
        )
        .expect("capture")
        .id
}

/// Overwrites the whole adjective bitmap of a stored drawer: the raw row write a
/// corrupt or foreign source would leave behind.
pub(super) fn write_adjective_bitmap(f: &Fixture, id: &str, bitmap: i64) {
    f.storage
        .row_store()
        .update(
            "drawers",
            BTreeMap::from([("adjectiveBitmap".to_string(), TypedValue::Bitmap(bitmap))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update adjectiveBitmap");
}

pub(super) fn stored_adjective_bitmap(f: &Fixture, id: &str) -> i64 {
    let row = f
        .storage
        .row_store()
        .query(
            "drawers",
            Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .expect("query drawers")
        .remove(0)
        .values;
    match row.get("adjectiveBitmap") {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v,
        other => panic!("adjectiveBitmap should be an integer, got {other:?}"),
    }
}

/// The raws a recall admits, each drawer mapped back to the raw it was seeded
/// with. A drawer the fixture did not seed is a failure, not a skipped row.
pub(super) fn recalled_raws(f: &Fixture, chain: Vec<Filter>, seeded: &BTreeMap<String, i64>) -> BTreeSet<i64> {
    f.estate
        .recall(RecallFrame::new(chain), NOW + 10_000)
        .collect_all()
        .iter()
        .map(|d| *seeded.get(&d.id).unwrap_or_else(|| panic!("recall returned an unseeded drawer {}", d.id)))
        .collect()
}

/// Compares the raws a reader admitted with the SPEC's set. Returns a message
/// naming the extra and the missing raws, or `None` when the sets match.
pub(super) fn admitted_mismatch(label: &str, admitted: &BTreeSet<i64>, expected: &[i64]) -> Option<String> {
    let expected: BTreeSet<i64> = expected.iter().copied().collect();
    if *admitted == expected {
        return None;
    }
    let extra: Vec<i64> = admitted.difference(&expected).copied().collect();
    let missing: Vec<i64> = expected.difference(admitted).copied().collect();
    Some(format!("{label}: admits extra raws {extra:?}, misses {missing:?} (ruling set {expected:?})"))
}

pub(super) fn digest(text: &str) -> String {
    substrate_kernel::sha256::hash(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

// --- Liveness readers (LOCUSKIT_SPEC § 5, Liveness) --------------------------

/// Cluster A, the only living state raws under the SPEC. Every other state raw,
/// declared or not, reads as raw 32 (retired), so each liveness reader is a
/// membership test against this set.
pub(super) const SP4_LIVING_RAWS: [i64; 4] = [0, 1, 2, 3];

/// The predicate every liveness fact carries, so the fact query's predicate filter
/// admits all of them.
pub(super) const SP4_PREDICATE: &str = "sp4_predicate";

/// Parent node for liveness drawers built with `Drawer::new` (a fixed UUID string).
pub(super) const SP4_PARENT: &str = "00000000-0000-4000-8000-000000000001";

/// The raws the fact-extraction source set admits: Cluster A plus raw 16
/// (Superseded). The fact query's source gate and the derivation filter's source
/// guard are checked against this same set.
pub(super) fn sp4_source_raws() -> Vec<i64> {
    let mut raws = SP4_LIVING_RAWS.to_vec();
    raws.push(State::Superseded.raw_value());
    raws
}

/// Reads one integer column of one stored row, accepting bitmap or int storage.
/// Panics when the row is missing, so a check never passes on an absent row.
pub(super) fn stored_bitmap(storage: &dyn Storage, table: &str, id: &str, column: &str) -> i64 {
    let rows = storage
        .row_store()
        .query(
            table,
            Some(&StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.to_string()))),
            &[],
            Some(1),
            None,
        )
        .expect("query row");
    let row = rows.first().unwrap_or_else(|| panic!("{table} row {id} is missing"));
    match row.get(column) {
        Some(TypedValue::Bitmap(v)) | Some(TypedValue::Int(v)) => *v,
        other => panic!("{table}.{column} of {id} should be an integer, got {other:?}"),
    }
}

/// Overwrites one integer column of one stored row through the row store, the same
/// raw write the existing fixtures make. It bypasses the write seam on purpose, so
/// the stored row is the one a corrupt or foreign write would leave behind.
pub(super) fn write_bitmap(storage: &dyn Storage, table: &str, id: &str, column: &str, value: i64) {
    storage
        .row_store()
        .update(
            table,
            BTreeMap::from([(column.to_string(), TypedValue::Bitmap(value))]),
            &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.to_string())),
        )
        .expect("update row bitmap");
}

/// Captures one source drawer in the default state 0. A test that needs another
/// state writes it with `write_bitmap` after the capture.
pub(super) fn sp4_capture(estate: &Estate, content: &str, at: i64) -> Drawer {
    estate
        .capture(
            CaptureFrame::new(content, CaptureChannel::Typed, "sp4", LatticeAnchor::udc("004"), "sp4-fixture", "sp4-test"),
            at,
        )
        .expect("capture source")
}

/// Files one kg-fact on `source_id` in state raw `raw` and returns it. The fact is
/// inserted at a declared bitmap (all fields 0) and the state raw is written after,
/// as the fact-ceiling fixture does, so the insert never depends on the state being declared.
pub(super) fn sp4_add_fact(estate: &Estate, storage: &dyn Storage, source_id: &str, content: &str, label: &str, raw: i64) -> KGFact {
    let mut fact = KGFact::new(
        format!("sp4-{label}"),
        format!("subject {label}"),
        SP4_PREDICATE.into(),
        format!("object {label}"),
        source_id.to_string(),
        NOW + raw,
    );
    fact.added_by = "sp4-fixture".into();
    fact.evidence_quote = content.to_string();
    fact.evidence_start = 0;
    fact.evidence_end = content.chars().count() as i64;
    fact.evidence_start_utf8_byte = 0;
    fact.evidence_end_utf8_byte = content.len() as i64;
    fact.source_digest = digest(content);
    fact.extractor_provider_id = "fixture".into();
    fact.extractor_model_id = "fixture".into();
    fact.extractor_model_version = "1".into();
    fact.extraction_schema_version = "sp4-v1".into();
    fact.adjective_bitmap = 0;
    estate.add_kg_fact(&fact).expect("insert KGFact");
    write_bitmap(storage, "kg_facts", &fact.id, "adjectiveBitmap", raw);
    let stored = stored_bitmap(storage, "kg_facts", &fact.id, "adjectiveBitmap") & 63;
    assert_eq!(stored, raw, "fixture stores state raw {raw} on fact {}", fact.id);
    fact
}

/// Seeds one fact per state raw in RAW_RANGE on one source drawer in state 0.
/// Returns the source id and each fact id mapped to the raw it was seeded with.
pub(super) fn sp4_seed_state_facts(estate: &Estate, storage: &dyn Storage, label: &str) -> (String, BTreeMap<String, i64>) {
    let content = format!("sp4 {label} source");
    let source = sp4_capture(estate, &content, NOW);
    let mut seeded = BTreeMap::new();
    for raw in RAW_RANGE {
        let fact = sp4_add_fact(estate, storage, &source.id, &content, &format!("{label}-{raw}"), raw);
        seeded.insert(fact.id, raw);
    }
    (source.id, seeded)
}

/// Maps the ids a reader returned back to the raws the fixture seeded them with.
/// An id the fixture did not seed is a failure, so no reader can pass on rows it
/// invented.
pub(super) fn sp4_raws(seeded: &BTreeMap<String, i64>, ids: &[String]) -> BTreeSet<i64> {
    ids.iter()
        .map(|id| *seeded.get(id).unwrap_or_else(|| panic!("reader returned an unseeded row {id}")))
        .collect()
}

/// An in-memory estate with the fact-canonical schema declared. Returns the store
/// (for the trait reads `Estate` does not expose), the estate, and the storage the
/// fixtures write through.
pub(super) fn in_memory_estate(owner: &str) -> (Arc<InMemoryDrawerStore>, Estate, Arc<dyn Storage>) {
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("drawer store"));
    let storage = store.storage().expect("storage");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");
    let estate = Estate::create(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new(owner), None)
        .expect("estate");
    (store, estate, storage)
}
