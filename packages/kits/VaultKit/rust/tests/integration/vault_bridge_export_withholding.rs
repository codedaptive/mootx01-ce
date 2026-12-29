use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

use uuid::Uuid;

use genius_locus_kit::{coordinator::EstateCoordinator, handle::EstateHandle};
use locus_kit::{
    adjectives::AdjectiveExportability,
    dataset_handle::IMPORT_EMBEDDING_MODEL_ID,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
};

use vault_kit::test_seams::{
    export_withholding, export_withholding_observing, with_withholding_adapter,
    WithholdingVaultAdapterSeam,
};
use vault_kit::{
    vault_adapter::VaultProgress, DrawerMapping, NoteIR, VaultAdapter, VaultBridge,
    VaultExportScope, VaultKitError,
};

const NOW: i64 = 1_700_000_000_000;
const VAULT: &str = "/virtual/vault";

#[derive(Default)]
struct RecorderState {
    writes: usize,
    withholding_calls: Vec<(Vec<NoteIR>, HashSet<String>)>,
}

struct Recorder(Arc<Mutex<RecorderState>>);

impl VaultAdapter for Recorder {
    fn to_ir(&self, _vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        Ok(vec![])
    }

    fn from_ir(&self, _notes: &[NoteIR], _vault_path: &Path) -> Result<(), VaultKitError> {
        self.0.lock().unwrap().writes += 1;
        Ok(())
    }

    fn from_ir_with_progress(
        &self,
        _notes: &[NoteIR],
        _vault_path: &Path,
        _progress: Option<&VaultProgress<'_>>,
    ) -> Result<(), VaultKitError> {
        self.0.lock().unwrap().writes += 1;
        Ok(())
    }
}

struct WithholdingRecorder(Arc<Mutex<RecorderState>>);

impl VaultAdapter for WithholdingRecorder {
    fn to_ir(&self, _vault_path: &Path) -> Result<Vec<NoteIR>, VaultKitError> {
        Ok(vec![])
    }

    fn from_ir(&self, _notes: &[NoteIR], _vault_path: &Path) -> Result<(), VaultKitError> {
        self.0.lock().unwrap().writes += 1;
        Ok(())
    }
}

impl WithholdingVaultAdapterSeam for WithholdingRecorder {
    fn from_ir_withholding(
        &self,
        notes: &[NoteIR],
        _vault_path: &Path,
        _progress: Option<&VaultProgress<'_>>,
        withholding: &HashSet<String>,
    ) -> Result<(), VaultKitError> {
        self.0.lock().unwrap().withholding_calls.push((notes.to_vec(), withholding.clone()));
        Ok(())
    }

    fn as_vault_adapter(&self) -> &dyn VaultAdapter {
        self
    }
}

fn open_estate() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.open(store, OwnerCredentials::new("withholding-test"), 0, 100).unwrap();
    (coordinator, handle)
}

fn receipts(coordinator: &EstateCoordinator, handle: &EstateHandle) -> Vec<String> {
    coordinator.diary_entries(handle, VaultBridge::RECEIPT_AGENT_NAME, 10)
        .unwrap().into_iter().map(|entry| entry.entry).collect()
}

fn frame(content: &str) -> CaptureFrame {
    let mut frame = CaptureFrame::new(
        content, CaptureChannel::ImportedFile, "notes", LatticeAnchor::udc("000"),
        "withholding-test", IMPORT_EMBEDDING_MODEL_ID,
    );
    frame.exportability = AdjectiveExportability::Public;
    frame
}

#[test]
fn unsupported_adapter_rejects_nonempty_withholding() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let bridge = VaultBridge::new(Arc::clone(&coordinator), Box::new(Recorder(state.clone())), DrawerMapping::default());
    let result = export_withholding(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None,
        &HashSet::from(["held.md".to_owned()]),
    );

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
    assert_eq!(state.lock().unwrap().writes, 0);
    assert!(receipts(&coordinator.lock().unwrap(), &handle).is_empty());
}

#[test]
fn unsupported_adapter_rejects_before_reading_closed_estate() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    coordinator.lock().unwrap().close(&handle).unwrap();
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let bridge = VaultBridge::new(Arc::clone(&coordinator), Box::new(Recorder(state.clone())), DrawerMapping::default());
    let result = export_withholding(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None,
        &HashSet::from(["held.md".to_owned()]),
    );

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
    assert_eq!(state.lock().unwrap().writes, 0);
}

#[test]
fn observing_hands_the_projection_over_before_the_adapter_writes() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    let captured = coordinator.lock().unwrap().capture_batch(&handle, vec![frame("# One"), frame("# Two")], NOW).unwrap();
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let seen: Mutex<Vec<(usize, HashMap<Uuid, String>)>> = Mutex::new(vec![]);
    let bridge = with_withholding_adapter(
        Arc::clone(&coordinator), Box::new(WithholdingRecorder(state.clone())), DrawerMapping::default(),
    );
    export_withholding_observing(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None, &HashSet::new(),
        &|projection| {
            seen.lock().unwrap().push((state.lock().unwrap().withholding_calls.len(), projection.drawer_id_by_lineage.clone()));
            HashSet::new()
        },
    ).unwrap();

    let expected: HashMap<Uuid, String> = captured.iter().map(|drawer| (drawer.lineage_id, drawer.id.clone())).collect();
    assert_eq!(seen.into_inner().unwrap(), vec![(0, expected)]);
    assert_eq!(state.lock().unwrap().withholding_calls.len(), 1);
}

#[test]
fn observing_refusal_never_calls_back() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let called = Mutex::new(false);
    let bridge = VaultBridge::new(Arc::clone(&coordinator), Box::new(Recorder(state.clone())), DrawerMapping::default());
    let result = export_withholding_observing(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None,
        &HashSet::from(["held.md".to_owned()]), &|_| {
            *called.lock().unwrap() = true;
            HashSet::new()
        },
    );

    assert!(matches!(result, Err(VaultKitError::AdapterError(_))));
    assert!(!called.into_inner().unwrap());
}

#[test]
fn observing_withholds_the_paths_the_callback_returns() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    coordinator.lock().unwrap().capture_batch(&handle, vec![frame("# Held"), frame("# Kept")], NOW).unwrap();
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let returned = || HashSet::from(["Agentic Memory/notes/held.md".to_owned()]);
    let bridge = with_withholding_adapter(
        Arc::clone(&coordinator), Box::new(WithholdingRecorder(state.clone())), DrawerMapping::default(),
    );
    let report = export_withholding_observing(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None, &HashSet::new(),
        &|_| returned(),
    ).unwrap();

    assert_eq!(state.lock().unwrap().withholding_calls[0].1, HashSet::from(["Agentic Memory/notes/held.md".to_owned()]));
    assert_eq!(report.notes_exported, 1);
    assert_eq!(report.note_paths, vec!["Agentic Memory/notes/kept.md".to_owned()]);
    let plain = Arc::new(Mutex::new(RecorderState::default()));
    let bridge = VaultBridge::new(Arc::clone(&coordinator), Box::new(Recorder(plain.clone())), DrawerMapping::default());
    let refused = export_withholding_observing(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None, &HashSet::new(),
        &|_| returned(),
    );

    assert!(matches!(refused, Err(VaultKitError::AdapterError(_))));
    assert_eq!(plain.lock().unwrap().writes, 0);
    assert_eq!(receipts(&coordinator.lock().unwrap(), &handle).len(), 1);
}

#[test]
fn unsupported_adapter_exports_with_empty_withholding() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let bridge = VaultBridge::new(Arc::clone(&coordinator), Box::new(Recorder(state.clone())), DrawerMapping::default());
    let report = export_withholding(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None, &HashSet::new(),
    ).unwrap();

    assert_eq!(report.notes_exported, 0);
    assert!(report.note_paths.is_empty());
    assert_eq!(state.lock().unwrap().writes, 1);
    assert_eq!(receipts(&coordinator.lock().unwrap(), &handle).len(), 1);
}

#[test]
fn withholding_adapter_leaves_held_paths_out_of_receipt() {
    let (coordinator, handle) = open_estate();
    let coordinator = Arc::new(Mutex::new(coordinator));
    coordinator.lock().unwrap().capture_batch(&handle, vec![frame("# Held"), frame("# Kept")], NOW).unwrap();
    let state = Arc::new(Mutex::new(RecorderState::default()));
    let withholding = HashSet::from(["Agentic Memory/notes/held.md".to_owned()]);
    let bridge = with_withholding_adapter(
        Arc::clone(&coordinator), Box::new(WithholdingRecorder(state.clone())), DrawerMapping::default(),
    );
    let report = export_withholding(
        &bridge, &handle, Path::new(VAULT), NOW, VaultExportScope::Exportable, None, &withholding,
    ).unwrap();

    let state = state.lock().unwrap();
    assert_eq!(state.writes, 0);
    assert_eq!(state.withholding_calls.len(), 1);
    let (notes, received_set) = &state.withholding_calls[0];
    let keys: HashSet<&str> = notes.iter().map(|note| note.stable_source_key.as_str()).collect();
    assert_eq!(keys, HashSet::from(["Agentic Memory/notes/held", "Agentic Memory/notes/kept"]));
    assert_eq!(notes.len(), 2);
    assert_eq!(received_set, &HashSet::from(["Agentic Memory/notes/held.md".to_owned()]));
    assert_eq!(report.notes_exported, 1);
    assert_eq!(report.note_paths, vec!["Agentic Memory/notes/kept.md".to_owned()]);
    let entries = receipts(&coordinator.lock().unwrap(), &handle);
    assert_eq!(entries.len(), 1);
    let receipt: serde_json::Value = serde_json::from_str(&entries[0]).unwrap();
    assert_eq!(receipt["notesExported"], 1);
}
