use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, Mutex};
use std::thread;
use locus_kit::adjectives::AdjectiveExportability;
use vault_kit::{test_seams::{ImportStage, MemoryVault, ResidentServiceSeams}, ReconcileReport, ResidentConflict};
use super::resident_support::{gate_note, seeded_gate, ResidentFixture, GATE_PATH, NOW};

#[derive(Debug)]
enum ImportEvent { Parked, Finished }

fn assert_import_export_cycle_gate(stage: ImportStage) {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let lineage = seeded_gate(&fixture, &vault);
    vault.put(GATE_PATH, &gate_note(lineage, "", "Vault edit text."));
    fixture.capture("# Conflict gate note\nEstate edit text.", Some(lineage), AdjectiveExportability::Public, NOW - 1_000);
    let service = Arc::new(fixture.service);
    let (event_tx, event_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let parked_once = AtomicBool::new(false);
    let hook_tx = event_tx.clone();
    service.set_import_hook(Some(Arc::new(move |observed| {
        if observed == stage && !parked_once.swap(true, Ordering::SeqCst) {
            hook_tx.send(ImportEvent::Parked).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));
    let importing_service = Arc::clone(&service);
    let importing = thread::spawn(move || {
        let result = importing_service.check_vault_now();
        event_tx.send(ImportEvent::Finished).unwrap();
        result
    });
    let event = event_rx.recv().unwrap();
    assert!(matches!(event, ImportEvent::Parked), "import must reach the requested stage: {event:?}");
    let (export_tx, export_rx) = mpsc::channel();
    let exporting_service = Arc::clone(&service);
    let exporting = thread::spawn(move || { export_tx.send(exporting_service.export_estate_now()).unwrap(); });
    while service.waiting_cycle_count() == 0 {
        assert!(matches!(export_rx.try_recv(), Err(mpsc::TryRecvError::Empty)), "export returned before the import released the gate");
        thread::yield_now();
    }
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Vault edit text.")));
    release_tx.send(()).unwrap();
    let imported = importing.join().unwrap();
    let exported = export_rx.recv().unwrap();
    exporting.join().unwrap();
    service.stop();
    assert_eq!(imported, ReconcileReport { conflicts_resolved: 1, ..Default::default() });
    assert_eq!(exported.conflicts_resolved, 0);
    assert_eq!(service.pending_conflicts(), vec![ResidentConflict::new(lineage, GATE_PATH.into(), "# Conflict gate note\nEstate edit text.".into(), NOW)]);
    assert!(vault.read(GATE_PATH).is_some_and(|text| text.contains("Estate edit text.") && !text.contains("Vault edit text.")));
}

#[test]
fn conflict_cycle_gate_before_lineage_lookup() { assert_import_export_cycle_gate(ImportStage::BeforeLineageLookup); }

#[test]
fn conflict_cycle_gate_after_vault_reread() { assert_import_export_cycle_gate(ImportStage::BeforeImport); }
