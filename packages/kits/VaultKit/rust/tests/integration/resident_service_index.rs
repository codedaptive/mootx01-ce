use locus_kit::{adjectives::AdjectiveExportability, frames::TunnelCaptureFrame};
use vault_kit::{test_seams::{MemoryVault, ResidentServiceSeams}, BlockedVaultImport, ReconcileReport};
use super::resident_support::{gate_note, ResidentFixture, GATE_PATH, NOW, ORIGINAL};

#[test]
fn blocked_import_preserves_sibling_bytes_and_index_membership() {
    let vault = MemoryVault::new();
    let f = ResidentFixture::new(&vault);
    let held = f.capture(ORIGINAL, None, AdjectiveExportability::Public, NOW - 2_000);
    let sibling = f.capture("# Sibling gate note\nSibling gate body. See [held note](conflict-gate-note.md).", None, AdjectiveExportability::Public, NOW - 1_000);
    let mut tunnel = TunnelCaptureFrame::new("gate", "conflicts", "gate", "conflicts", "conflict-gate-note", "conflict-gate");
    tunnel.source_drawer_id = Some(sibling.id);
    tunnel.target_drawer_id = Some(held.id);
    f.coordinator.lock().unwrap().capture_tunnel(&f.handle, tunnel, NOW).unwrap();
    f.service.start().unwrap();
    let sibling_path = "gate/conflicts/sibling-gate-note.md";
    let index_path = "gate/conflicts/index.md";
    let control_sibling = vault.read(sibling_path);
    let control_index = vault.read(index_path);
    assert!(control_sibling.as_ref().is_some_and(|text| text.contains("[held note](conflict-gate-note.md)")));
    assert_eq!(control_index.as_deref(), Some("# Index\n\n- [conflict-gate-note](conflict-gate-note.md)\n- [sibling-gate-note](sibling-gate-note.md)\n"));
    let rejected = gate_note(held.lineage_id, "exportability: private\n", "Vault rejected body.");
    vault.put(GATE_PATH, &rejected);
    assert_eq!(f.service.export_estate_now(), ReconcileReport { sync_count: 1, ..Default::default() });
    f.service.stop();
    assert_eq!(vault.read(GATE_PATH), Some(rejected));
    assert_eq!(vault.read(sibling_path), control_sibling);
    assert_eq!(vault.read(index_path), control_index);
    assert_eq!(f.service.blocked_imports(), vec![BlockedVaultImport::new(GATE_PATH.into(), NOW)]);
}
