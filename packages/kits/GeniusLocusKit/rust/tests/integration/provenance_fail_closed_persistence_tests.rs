//! Persistence paths share estate setup but exercise distinct consolidation and branch verbs.
//! The table macro reports each raw value and branch verb independently.

use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::{CaptureChannel, DrawerFeatureFlags};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::storage::Storage;
use persistence_kit::types::{Column, TypedValue};
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use substrate_kernel::bit_field;
use synapsekit::vector_store::VectorStore;
use uuid::Uuid;

use crate::attached_corpus::{attached_corpus, register_attached};

const NOW: i64 = 1_700_000_000_000;
const DAY: i64 = 86_400_000;
const BODIES: [&str; 4] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
    "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
];
const FIFTH: &str = "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria confirmed the Falcon rollout checklist.";

fn open_estate() -> (EstateCoordinator, EstateHandle, Arc<InMemoryStorage>) {
    let mut coord = EstateCoordinator::new();
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(storage.clone(), NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("provenance-test"), 0, 100).unwrap();
    let vector_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    coord.register_vector_store(&handle, Arc::new(VectorStore::open(vector_storage).unwrap()));
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(&mut coord, &handle, corpus);
    (coord, handle, storage)
}

fn frame(body: &str) -> CaptureFrame {
    CaptureFrame::new(body, CaptureChannel::Typed, "inbox", LatticeAnchor::udc("000"), "tester", "test-v1")
}

fn set_raw(storage: &InMemoryStorage, row: &Drawer, raw: i64) {
    // A foreign stored row can contain a value the normal mutation gate rejects.
    storage.row_store().update("drawers",
        std::collections::BTreeMap::from([("provenance".to_owned(), TypedValue::Bitmap(bit_field::write_field(raw, row.provenance, 30, 6)))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(row.id.clone()))).unwrap();
}

fn fingerprint_all(coord: &EstateCoordinator, handle: &EstateHandle, now: i64) {
    for d in coord.all_drawers(handle).unwrap() {
        if !d.content.is_empty() {
            coord.write_structural_fingerprint(handle, &d.id, &d.content, now).unwrap();
        }
    }
}

fn cluster(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    BODIES.iter().map(|body| coord.capture(handle, frame(body), NOW).unwrap().id).collect()
}

fn sweep(coord: &EstateCoordinator, handle: &EstateHandle) {
    fingerprint_all(coord, handle, NOW + 90 * DAY);
    assert_eq!(coord.consolidation_sweep(handle, NOW + 91 * DAY, &ConsolidationConfig::default(), None).unwrap(), 1);
}

fn active_vague(coord: &EstateCoordinator, handle: &EstateHandle) -> Drawer {
    coord.all_drawers(handle).unwrap().into_iter()
        .find(|d| d.operational_bitmap & DrawerFeatureFlags::IS_VAGUE != 0 && d.state() != State::Superseded)
        .expect("active vague drawer")
}

fn consolidation_persists_undeclared_provenance_as_secret(raw: i64, expected: i64) {
    let (coord, handle, storage) = open_estate();
    let ids = cluster(&coord, &handle);
    set_raw(&storage, &coord.estate_for(&handle).unwrap().get_drawer(&ids[0]).unwrap().unwrap(), raw);
    sweep(&coord, &handle);
    assert_eq!(bit_field::extract_field(active_vague(&coord, &handle).provenance, 30, 6), expected, "fresh cluster raw {raw}");
}

fn fold_in_persists_undeclared_provenance_as_secret(raw: i64, expected: i64) {
    let (coord, handle, storage) = open_estate();
    cluster(&coord, &handle);
    sweep(&coord, &handle);
    let vague = active_vague(&coord, &handle);
    set_raw(&storage, &vague, raw);
    coord.capture(&handle, frame(FIFTH), NOW + 91 * DAY + 1000).unwrap();
    fingerprint_all(&coord, &handle, NOW + 91 * DAY + 3_600_000);
    let mut config = ConsolidationConfig::default();
    config.hamming_ceiling = Some(90);
    let report = coord.consolidation_sweep_report(&handle, NOW + 183 * DAY, &config, None).unwrap();
    assert_eq!(report.fold_ins, 1, "setup: one fold-in");
    assert_eq!(bit_field::extract_field(active_vague(&coord, &handle).provenance, 30, 6), expected, "fold-in raw {raw}");
}

fn repair_prologue_promotes_undeclared_constituent_provenance(raw: i64, expected: i64) {
    let (coord, handle, storage) = open_estate();
    let ids = cluster(&coord, &handle);
    sweep(&coord, &handle);
    let vague = active_vague(&coord, &handle);
    set_raw(&storage, &coord.estate_for(&handle).unwrap().get_drawer(&ids[0]).unwrap().unwrap(), raw);
    coord.consolidation_sweep_report(&handle, NOW + 92 * DAY, &ConsolidationConfig::default(), None).unwrap();
    let repaired = coord.estate_for(&handle).unwrap().get_drawer(&vague.id).unwrap().unwrap();
    assert_eq!(bit_field::extract_field(repaired.provenance, 30, 6), expected, "repair raw {raw}");
}

fn branch_copies_persist_undeclared_provenance_as_secret(raw: i64, expected: i64) {
    let (mut coord, handle, storage) = open_estate();
    let content = "branch provenance source";
    let row = coord.capture(&handle, frame(content), NOW).unwrap();
    set_raw(&storage, &row, raw);
    let id = coord.glk_derive_branch("derive", &handle, NOW).unwrap();
    let rows = coord.branch_handle_for(id).unwrap().branch_estate_for_tests().all_drawers().unwrap();
    let copy = rows.iter().find(|d| d.content == content).expect("derived row");
    assert_eq!(bit_field::extract_field(copy.provenance, 30, 6), expected, "derive raw {raw}");
}

macro_rules! cases {
    ($($name:ident: $test:ident($($arg:expr),+);)+) => {
        $(#[test] fn $name() { $test($($arg),+); })+
    };
}

cases! {
    consolidation_raw_8: consolidation_persists_undeclared_provenance_as_secret(8, 48);
    consolidation_raw_63: consolidation_persists_undeclared_provenance_as_secret(63, 48);
    consolidation_raw_16: consolidation_persists_undeclared_provenance_as_secret(16, 16);
    fold_in_raw_8: fold_in_persists_undeclared_provenance_as_secret(8, 48);
    fold_in_raw_63: fold_in_persists_undeclared_provenance_as_secret(63, 48);
    fold_in_raw_16: fold_in_persists_undeclared_provenance_as_secret(16, 16);
    repair_raw_8: repair_prologue_promotes_undeclared_constituent_provenance(8, 48);
    repair_raw_63: repair_prologue_promotes_undeclared_constituent_provenance(63, 48);
    repair_raw_16: repair_prologue_promotes_undeclared_constituent_provenance(16, 16);
    derive_raw_8: branch_copies_persist_undeclared_provenance_as_secret(8, 48);
    derive_raw_63: branch_copies_persist_undeclared_provenance_as_secret(63, 48);
    derive_raw_16: branch_copies_persist_undeclared_provenance_as_secret(16, 16);
}
