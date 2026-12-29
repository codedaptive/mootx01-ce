//! Shared fixtures for the S-241 legacy regression tests: the two backends, the
//! seeded pair, the request builders, edge seeding and the history recorder type.

use std::sync::{Arc, Mutex};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{conflict_proposal_digests, AtomicConflictProposalOutcome, AtomicConflictProposalRequest, DrawerStore};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use uuid::Uuid;
use crate::scratch::ScratchDir;

/// 2023-11-14T22:13:20Z in milliseconds.
pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) const WITHDRAWN_RAW: i64 = 3;
pub(super) const PROPOSED_RAW: i64 = 1;
pub(super) const LIVE_RAW: i64 = 0;

/// The Rust ARIA replay identity shape: `aria-v2:` and 64 lowercase hex digits.
pub(super) const LEGACY_REPLAY: &str = "aria-v2:4837c937a4aca9253c18772e0e5a771d440680b3008a49c5f15ee8d61074b30c";

#[derive(Debug, Clone, Copy)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// Field order is drop order: `store` closes before `_scratch` removes the directory.
pub(super) struct Fixture {
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) source: Drawer,
    pub(super) target: Drawer,
    _scratch: ScratchDir,
}

pub(super) fn open(backend: Backend) -> Fixture {
    let scratch = ScratchDir::new("s241-legacy");
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::Sqlite => Arc::new(SqliteDrawerStore::from_path(&scratch.file("s241_legacy.db"), NOW, None, 5.0).unwrap()),
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
    };
    let storage = store.storage().expect("storage must be available");
    let nodes = NodeStore::new(storage, None);
    let root = nodes.create_root("Estate", NOW).unwrap();
    let wing = nodes.create_node("Wing", root.id, NOW).unwrap();
    let room = nodes.create_node("Room", wing.id, NOW).unwrap();
    let room_id = room.id.to_string();
    let [source, target] = ["source", "target"].map(|label| {
        let mut drawer = Drawer::new(Uuid::new_v4().to_string(), &format!("{label} evidence"), &room_id, "test", NOW, "test-model");
        drawer.udc_code = "001".to_owned();
        store.add_drawer(&drawer, NOW).unwrap();
        drawer
    });
    Fixture { store, source, target, _scratch: scratch }
}

pub(super) fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    false
}

/// Each filing a recorder sees appends one history vector. Each recorder has its own
/// buffer, so tests that run in parallel do not share one.
pub(super) type Calls = Mutex<Vec<Vec<(Option<u8>, String)>>>;

/// The hunt's canonical pair spelling: both ids lowercased, sorted, joined by a double bar.
pub(super) fn pair_key(source: &Drawer, target: &Drawer) -> String {
    let mut ordered = [source.id.to_lowercase(), target.id.to_lowercase()];
    ordered.sort();
    format!("{}||{}", ordered[0], ordered[1])
}

/// The filing request for one replay identity on the given rows. The digests bind
/// those rows as they are passed in.
pub(super) fn request_from(source: &Drawer, target: &Drawer, replay: &str) -> AtomicConflictProposalRequest {
    let pair_key = pair_key(source, target);
    let renewal_identity = format!("tier1:{pair_key}:evidence-1");
    let (source_digest, evidence_digest) = conflict_proposal_digests(source, target, 1, &renewal_identity);
    AtomicConflictProposalRequest {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key,
        tier: 1,
        label: format!("{renewal_identity} proposed contradiction"),
        renewal_identity,
        replay_identity: replay.to_owned(),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    }
}

pub(super) fn request_with(fixture: &Fixture, replay: &str) -> AtomicConflictProposalRequest {
    request_from(&fixture.source, &fixture.target, replay)
}

/// Stores a contradiction on the given endpoints at lifecycle `raw`, optionally tombstoned.
pub(super) fn seed_edge(fixture: &Fixture, label: &str, raw: i64, tombstoned: bool, endpoints: (String, String)) -> String {
    let id = Uuid::new_v4().to_string();
    let mut tunnel = Tunnel::new(
        id.clone(),
        "Wing".to_owned(), "Room".to_owned(), "Wing".to_owned(), "Room".to_owned(),
        label.to_owned(), "test".to_owned(), NOW,
    );
    tunnel.kind = TunnelKind::Contradicts;
    tunnel.source_drawer_id = Some(endpoints.0);
    tunnel.target_drawer_id = Some(endpoints.1);
    tunnel.operational_bitmap = raw << 3;
    tunnel.tombstoned_at = tombstoned.then_some(NOW);
    fixture.store.add_tunnel(&tunnel).unwrap();
    id
}

pub(super) fn seed_on_pair(fixture: &Fixture, label: &str, raw: i64, tombstoned: bool) -> String {
    seed_edge(fixture, label, raw, tombstoned, (fixture.source.id.clone(), fixture.target.id.clone()))
}

/// Every contradiction row, tombstoned rows included: the physical rows the filer writes
/// and the assertions count. `all_tunnels` hides tombstoned rows, so the ids come from the
/// row store and each row is read back through `get_tunnel`.
pub(super) fn contradiction_tunnels(fixture: &Fixture) -> Vec<Tunnel> {
    let storage = fixture.store.storage().expect("storage must be available");
    let predicate = StoragePredicate::Eq(Column::new("tunnels", "kind_id"), TypedValue::Int(TunnelKind::Contradicts.raw_value()));
    let rows = storage.row_store().query("tunnels", Some(&predicate), &[], None, None).unwrap();
    rows.iter()
        .map(|row| {
            let id = match row.get("id") {
                Some(TypedValue::Text(id)) => id.clone(),
                other => panic!("a tunnel row without a text id: {other:?}"),
            };
            fixture.store.get_tunnel(&id).unwrap().expect("a stored contradiction row reads back")
        })
        .collect()
}

pub(super) fn describe(outcome: &AtomicConflictProposalOutcome) -> &'static str {
    match outcome {
        AtomicConflictProposalOutcome::Created { .. } => "created",
        AtomicConflictProposalOutcome::Existing { .. } => "existing",
        AtomicConflictProposalOutcome::Settled => "settled",
        AtomicConflictProposalOutcome::Stale => "stale",
    }
}
