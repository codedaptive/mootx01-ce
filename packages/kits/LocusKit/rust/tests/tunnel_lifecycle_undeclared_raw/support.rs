//! Shared fixtures for the undeclared lifecycle raw tests: the two backends,
//! the tunnel and contradiction builders, the seeded pair and its filing request.

use std::sync::Arc;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{
    conflict_proposal_digests, AtomicConflictProposalOutcome, AtomicConflictProposalRequest,
    DrawerStore,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use uuid::Uuid;
use crate::s241_proposal_filing_tests::stored_label;
use crate::scratch::ScratchDir;

/// 2023-11-14T22:13:20Z in milliseconds, the time origin the atomic filing tests use.
pub(super) const NOW: i64 = 1_700_000_000_000;

/// The lifecycle raws outside the declared 0-3 range.
pub(super) const UNDECLARED_RAWS: [i64; 4] = [4, 5, 6, 7];

/// The two storage backends that every store-level check runs against.
#[derive(Debug, Clone, Copy)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// A tunnel whose bits 3-5 hold `raw`. Every other bitmap field is zero, so the
/// tunnel carries no retired, endorsed or contested flag.
pub(super) fn tunnel(id: &str, raw: i64, kind: TunnelKind, source: Option<&str>, target: Option<&str>) -> Tunnel {
    let mut t = Tunnel::new(
        id.to_string(),
        "Wing".to_string(),
        "Room".to_string(),
        "Wing".to_string(),
        "Room".to_string(),
        format!("edge-{id}"),
        "test".to_string(),
        NOW,
    );
    t.kind = kind;
    t.source_drawer_id = source.map(str::to_string);
    t.target_drawer_id = target.map(str::to_string);
    t.operational_bitmap = raw << 3;
    t
}

/// An open store on one backend. The field order is drop order: the store closes
/// before `_scratch` removes the directory that holds the SQLite file.
pub(super) struct OpenStore {
    pub(super) store: Arc<dyn DrawerStore>,
    _scratch: ScratchDir,
}

pub(super) fn open_store(backend: Backend) -> OpenStore {
    let scratch = ScratchDir::new("tunnel-lifecycle-raw");
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::Sqlite => {
            let path = scratch.file("tunnel_lifecycle_raw.db");
            Arc::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap())
        }
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
    };
    OpenStore { store, _scratch: scratch }
}

/// Two drawers in one room of a root -> Wing -> Room tree, on the store's own storage.
pub(super) fn seed_pair(store: &Arc<dyn DrawerStore>) -> (Drawer, Drawer) {
    let storage = store.storage().expect("storage must be available");
    let nodes = NodeStore::new(storage, None);
    let root = nodes.create_root("Estate", NOW).unwrap();
    let wing = nodes.create_node("Wing", root.id, NOW).unwrap();
    let room = nodes.create_node("Room", wing.id, NOW).unwrap();
    let room_id = room.id.to_string();
    let mut source = Drawer::new(Uuid::new_v4().to_string(), "source evidence", &room_id, "test", NOW, "test-model");
    source.udc_code = "001".to_owned();
    let mut target = Drawer::new(Uuid::new_v4().to_string(), "target evidence", &room_id, "test", NOW, "test-model");
    target.udc_code = "001".to_owned();
    store.add_drawer(&source, NOW).unwrap();
    store.add_drawer(&target, NOW).unwrap();
    (source, target)
}

fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    false
}

/// The filing request for the pair, built the way the hunt builds it: the pair key
/// is the sorted, lowercased ids joined by a double bar.
pub(super) fn request(source: &Drawer, target: &Drawer) -> AtomicConflictProposalRequest {
    let mut ordered = [source.id.to_lowercase(), target.id.to_lowercase()];
    ordered.sort();
    let pair_key = format!("{}||{}", ordered[0], ordered[1]);
    let renewal_identity = format!("tier1:{pair_key}:evidence-1");
    let (source_digest, evidence_digest) = conflict_proposal_digests(source, target, 1, &renewal_identity);
    AtomicConflictProposalRequest {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key,
        tier: 1,
        label: format!("{renewal_identity} proposed contradiction"),
        renewal_identity,
        replay_identity: "aria-v2:evidence-1".to_owned(),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    }
}

/// A stored contradiction shaped the way the filer writes one: the label is the
/// request label with the replay identity's v1 marker, the endpoints are the two
/// drawers, and bits 3-5 hold `raw`.
pub(super) fn replay_tunnel(request: &AtomicConflictProposalRequest, raw: i64) -> Tunnel {
    let mut t = Tunnel::new(
        Uuid::new_v4().to_string(),
        "Wing".to_string(),
        "Room".to_string(),
        "Wing".to_string(),
        "Room".to_string(),
        stored_label(&request.label, &request.replay_identity),
        "test".to_string(),
        NOW,
    );
    t.kind = TunnelKind::Contradicts;
    t.source_drawer_id = Some(request.source_drawer_id.clone());
    t.target_drawer_id = Some(request.target_drawer_id.clone());
    t.operational_bitmap = raw << 3;
    t
}

/// The outcome named as the Swift port names it, so both ports' failure lines read alike.
pub(super) fn describe(outcome: &AtomicConflictProposalOutcome) -> &'static str {
    match outcome {
        AtomicConflictProposalOutcome::Created { .. } => "created",
        AtomicConflictProposalOutcome::Existing { .. } => "existing",
        AtomicConflictProposalOutcome::Settled => "settled",
        AtomicConflictProposalOutcome::Stale => "stale",
    }
}
