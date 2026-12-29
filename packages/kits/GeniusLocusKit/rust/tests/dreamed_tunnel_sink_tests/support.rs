//! Shared setup for the dream sink suites, twin of Swift
//! `DreamedTunnelSinkSupport.swift`. Over 150 lines because the audit-refusing
//! storage wrapper must forward every `Storage`, `StorageTransaction` and
//! `AuditLog` method, and it is setup, so it lives here rather than in a test file.

use std::collections::HashSet;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};

use genius_locus_kit::{DreamGateVerdict, DreamedTunnelCandidate, EstateCoordinator, EstateHandle};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::audit_log::{AuditEvent, AuditLog};
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::{StorageError, StorageResult};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::observer::StorageObserver;
use persistence_kit::row_store::RowStore;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction};
use persistence_kit::types::RowKey;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// The sink instant in epoch milliseconds.
pub(super) const NOW: i64 = 1_773_500_966_000;
/// Bit 13 of a tunnel's operational bitmap: the retired flag.
pub(super) const RETIRED_BIT: i64 = 1 << 13;

pub(super) const ID_A: &str = "00000000-0000-0000-0000-00000000000A";
pub(super) const ID_B: &str = "00000000-0000-0000-0000-00000000000B";
pub(super) const ID_C: &str = "00000000-0000-0000-0000-00000000000C";

pub(super) fn open() -> (EstateCoordinator, EstateHandle) {
    let mut coordinator = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coordinator
        .open(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner-dream-sink"), 0, 100)
        .expect("open");
    (coordinator, handle)
}

struct RefusingAudit {
    inner: Arc<dyn AuditLog>,
    armed: Arc<AtomicBool>,
}

impl AuditLog for RefusingAudit {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        if self.armed.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable { reason: "injected audit refusal".into() });
        }
        self.inner.append(event)
    }

    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        if self.armed.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable { reason: "injected audit refusal".into() });
        }
        self.inner.append_batch(events)
    }

    fn iterate(&self, after: Option<HLC>, row_id: Option<RowKey>, limit: usize) -> StorageResult<Vec<AuditEvent>> {
        self.inner.iterate(after, row_id, limit)
    }

    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> {
        self.inner.events_for_row(row_id)
    }

    fn row_ids_with_audit_verbs(&self, row_ids: &[RowKey], verbs: &[&str]) -> StorageResult<HashSet<RowKey>> {
        self.inner.row_ids_with_audit_verbs(row_ids, verbs)
    }

    fn count(&self) -> StorageResult<usize> {
        self.inner.count()
    }
}

struct RefusingTxn<'a> {
    inner: &'a dyn StorageTransaction,
    armed: Arc<AtomicBool>,
}

impl StorageTransaction for RefusingTxn<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: self.inner.audit_log(), armed: self.armed.clone() })
    }
}

struct RefusingStorage {
    inner: Arc<dyn Storage>,
    armed: Arc<AtomicBool>,
}

impl Storage for RefusingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: self.inner.audit_log(), armed: self.armed.clone() })
    }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, &mut |txn| {
            block(&RefusingTxn { inner: txn, armed: self.armed.clone() })
        })
    }
}

pub(super) fn open_refusing_audit() -> (EstateCoordinator, EstateHandle, Arc<AtomicBool>) {
    let armed = Arc::new(AtomicBool::new(false));
    let storage: Arc<dyn Storage> = Arc::new(RefusingStorage {
        inner: Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
        armed: armed.clone(),
    });
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).expect("store"));
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("owner-dream-sink"), 0, 100).expect("open");
    (coordinator, handle, armed)
}

pub(super) fn drawer(coordinator: &EstateCoordinator, handle: &EstateHandle, body: &str) -> String {
    coordinator
        .capture(handle, CaptureFrame::new(body, CaptureChannel::Typed, "dream-room",
            LatticeAnchor::udc("000"), "dream-sink-tests", "test-model-v1"), NOW)
        .expect("capture")
        .id
}

pub(super) fn gated(a: &str, b: &str, id: Uuid) -> DreamedTunnelCandidate {
    DreamedTunnelCandidate {
        source_drawer_id: a.to_string(),
        target_drawer_id: b.to_string(),
        gate: DreamGateVerdict::Passed,
        new_tunnel_id: id,
    }
}

/// Count up to 100,000 estate audit events, read in HLC order.
pub(super) fn audit_count(coordinator: &EstateCoordinator, handle: &EstateHandle) -> usize {
    coordinator.audit_events(handle, None, 100_000).expect("audit events").len()
}

pub(super) fn pair(coordinator: &EstateCoordinator, handle: &EstateHandle, a: &str, b: &str) -> Vec<Tunnel> {
    let mut want = [a.to_string(), b.to_string()];
    want.sort();
    coordinator.estate_for(handle).expect("estate").all_tunnels().expect("tunnels")
        .into_iter()
        .filter(|t| {
            let mut ends = [
                t.source_drawer_id.clone().unwrap_or_default(),
                t.target_drawer_id.clone().unwrap_or_default(),
            ];
            ends.sort();
            ends == want
        })
        .collect()
}

/// Insert a tunnel `source -> target` with the given id and `filed_at`
/// (epoch ms) through LocusKit's audited insert; `dreamed` sets the dreamed
/// provenance bit, otherwise the tunnel is declared.
pub(super) fn seed(coordinator: &EstateCoordinator, handle: &EstateHandle, source: &str, target: &str, id: &str, filed_at: i64, dreamed: bool) {
    let mut tunnel = Tunnel::new(id.to_string(), "w".into(), "dream-room".into(), "w".into(), "dream-room".into(),
        "seeded".into(), "user".into(), filed_at);
    tunnel.kind = TunnelKind::References;
    tunnel.source_drawer_id = Some(source.to_string());
    tunnel.target_drawer_id = Some(target.to_string());
    let tunnel = if dreamed { tunnel.with_dreamed_provenance() } else { tunnel };
    coordinator.estate_for(handle).expect("estate").add_tunnel_audited(&tunnel, "user", filed_at).expect("seed");
}

pub(super) fn retire(coordinator: &EstateCoordinator, handle: &EstateHandle, id: &str) {
    coordinator.retire_tunnel(handle, id, "dreaming-daemon", NOW / 1_000).expect("retire");
}

pub(super) fn snapshot(coordinator: &EstateCoordinator, handle: &EstateHandle, id: &str) -> Tunnel {
    coordinator.estate_for(handle).expect("estate").get_tunnel(id).expect("read").expect("present")
}

pub(super) fn sorted_ids(tunnels: Vec<Tunnel>) -> Vec<String> {
    let mut ids: Vec<String> = tunnels.into_iter().map(|t| t.id).collect();
    ids.sort();
    ids
}
