// codechi:test rit
//! The estate-status counts (`count_status_drawers`, `count_status_kg_facts`)
//! are COUNT queries: with every query of the `drawers` table faulted they
//! still answer, and with the fault disarmed they equal the counts the status
//! took from loaded rows. Twin of Swift `StatusCountsTests.countsAreQueries`.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::status_counts::{DrawerStatusCounts, KGFactStatusCounts};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage, StorageError};
use uuid::Uuid;

const NOW: i64 = 1_790_000_000_000;

#[test]
fn status_counts_answer_with_the_drawers_query_faulted_and_match_the_loaded_rows() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let cell = FaultCell::for_table("drawers");
    let faulting: Arc<dyn Storage> = Arc::new(FaultingStorage::new(storage, cell.clone()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(faulting, NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("status-counts-test"), 0, 100).unwrap();

    let frame = |content: &str, sensitivity: AdjectiveSensitivity, subject: Option<&str>| {
        let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, "status-counts",
            LatticeAnchor::udc("000"), "status-counts-test", "deterministic");
        frame.sensitivity = sensitivity;
        frame.subject = subject.map(str::to_owned);
        frame
    };
    let source = coordinator.capture(&handle,
        frame("a visible drawer with a subject", AdjectiveSensitivity::Normal, Some("a subject")), NOW).unwrap();
    coordinator.capture(&handle, frame("a visible drawer without one", AdjectiveSensitivity::Normal, None), NOW).unwrap();
    coordinator.capture(&handle, frame("a restricted drawer", AdjectiveSensitivity::Restricted, None), NOW).unwrap();
    coordinator.capture(&handle, frame("a secret drawer", AdjectiveSensitivity::Secret, Some("hidden")), NOW).unwrap();
    coordinator.add_kg_fact(&handle, "Status", "counts", "facts", &source.id, NOW).unwrap();

    // The counts the status took from loaded rows, before this change.
    let drawers = coordinator.all_drawers(&handle).unwrap();
    let visible: Vec<_> = drawers.iter()
        .filter(|d| d.tombstoned_at.is_none() && d.adjective_sensitivity().is_bulk_exportable()).collect();
    let eligible: Vec<_> = visible.iter().filter(|d| !d.content.is_empty()).collect();
    let loaded = DrawerStatusCounts {
        active: visible.iter().filter(|d| d.state().is_cluster_a()).count(),
        subject_eligible: eligible.len(),
        subject_bearing: eligible.iter().filter(|d| d.subject.is_some()).count(),
    };
    let facts = coordinator.recall_kg_facts(&handle).unwrap();
    // Every active fact that passes derivation acceptance, provisional or
    // accepted: the number Swift reports.
    let loaded_facts = KGFactStatusCounts { active: facts.len() };
    assert_eq!(loaded, DrawerStatusCounts { active: 2, subject_eligible: 2, subject_bearing: 1 });
    assert_eq!(coordinator.count_status_drawers(&handle).unwrap(), loaded);
    assert_eq!(coordinator.count_status_kg_facts(&handle).unwrap(), loaded_facts);

    // Every read of a drawer row now fails; the counts still answer.
    cell.arm(StorageError::BackendUnavailable { reason: "INJECTED_FAULT".into() });
    assert!(coordinator.all_drawers(&handle).is_err(), "the seam faults drawer reads");
    assert_eq!(coordinator.count_status_drawers(&handle).unwrap(), loaded);
    assert_eq!(coordinator.count_status_kg_facts(&handle).unwrap(), loaded_facts);
    cell.disarm();
}
