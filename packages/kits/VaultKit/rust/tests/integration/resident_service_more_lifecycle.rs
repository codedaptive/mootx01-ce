use std::sync::{atomic::{AtomicBool, Ordering}, mpsc, Arc, Mutex};
use std::thread;
use locus_kit::{adjectives::{AdjectiveExportability, AdjectiveSensitivity}, drawer_operational::CaptureChannel, estate_types::LatticeAnchor, frames::CaptureFrame};
use vault_kit::{test_seams::{CycleStage, MemoryVault, ResidentServiceSeams}, BlockedVaultImport, DrawerMapping, ReconcileReport};
use super::resident_support::{ResidentFixture, NOW};

fn assert_restricted_lineage(by_moot_id: bool) {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let lineage = DrawerMapping::lineage_id("protected");
    let mut frame = CaptureFrame::new("# Original protected content\nKeep this original body.", CaptureChannel::Typed, "protected", LatticeAnchor::udc("000"), "resident-test", "test-v1");
    frame.lineage_id = Some(lineage);
    frame.sensitivity = AdjectiveSensitivity::Restricted;
    frame.wing = Some("gate".into());
    let seed = f.coordinator.lock().unwrap().capture(&f.handle, frame, NOW - 1_000).unwrap();
    let path = if by_moot_id { "gate/protected/original-protected-content.md" } else { "protected.md" };
    let identity = if by_moot_id { format!("moot_id: {lineage}\n") } else { String::new() };
    vault.put(path, &format!("---\n{identity}wing: gate\nroom: protected\n---\n# Unmarked replacement\nThis must not replace protected content."));
    f.service.start().unwrap();
    f.service.stop();
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(path.into(), NOW)]);
    let rows = f.coordinator.lock().unwrap().drawers_carrying_lineages(&f.handle, &[lineage]).unwrap();
    assert_eq!(rows.into_iter().map(|row| (row.id, row.content)).collect::<Vec<_>>(),
        vec![(seed.id, "# Original protected content\nKeep this original body.".to_string())]);
}

#[test]
fn resident_rejects_update_to_restricted_lineage_by_moot_id() { assert_restricted_lineage(true); }

#[test]
fn resident_rejects_update_to_restricted_lineage_by_path() { assert_restricted_lineage(false); }

#[test]
fn fence_property_non_exportable_never_crosses_to_vault() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    f.capture("# Confidential\nMust never appear in vault.", None, AdjectiveExportability::Private, NOW - 2_000);
    f.capture("# Public control\nVisible content.", None, AdjectiveExportability::Public, NOW - 1_000);
    f.service.start().unwrap();
    f.service.stop();
    assert!(vault.read("gate/conflicts/public-control.md").is_some_and(|text| text.contains("Visible content.")));
    assert_eq!(vault.read("gate/conflicts/confidential.md"), None);
}

#[test]
fn stop_resumes_queued_resident_cycles() {
    let vault = MemoryVault::new();
    let fixture = ResidentFixture::new(&vault);
    let service = Arc::new(fixture.service);
    service.start().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let once = AtomicBool::new(false);
    service.set_cycle_hook(Some(Arc::new(move |stage| {
        if stage == CycleStage::VaultCheck && !once.swap(true, Ordering::SeqCst) {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));
    let active_service = Arc::clone(&service);
    let active = thread::spawn(move || active_service.check_vault_now());
    entered_rx.recv().unwrap();
    let (done_tx, done_rx) = mpsc::channel();
    let checking_service = Arc::clone(&service);
    let checking_tx = done_tx.clone();
    let checking = thread::spawn(move || checking_tx.send(("check", checking_service.check_vault_now())).unwrap());
    let exporting_service = Arc::clone(&service);
    let exporting = thread::spawn(move || done_tx.send(("export", exporting_service.export_estate_now())).unwrap());
    while service.waiting_cycle_count() != 2 {
        assert!(matches!(done_rx.try_recv(), Err(mpsc::TryRecvError::Empty)));
        thread::yield_now();
    }
    service.stop();
    let mut resumed = vec![done_rx.recv().unwrap(), done_rx.recv().unwrap()];
    resumed.sort_by_key(|item| item.0);
    assert_eq!(resumed, vec![("check", ReconcileReport::default()), ("export", ReconcileReport::default())]);
    release_tx.send(()).unwrap();
    assert_eq!(active.join().unwrap(), ReconcileReport::default());
    checking.join().unwrap();
    exporting.join().unwrap();
    assert_eq!(service.waiting_cycle_count(), 0);
    assert_eq!(service.check_vault_now(), ReconcileReport::default());
    assert_eq!(service.export_estate_now(), ReconcileReport::default());
}
