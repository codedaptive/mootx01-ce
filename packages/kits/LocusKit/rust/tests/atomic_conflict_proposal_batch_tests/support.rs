//! Setup shared by the batch conflict-proposal tests: the backends, the four-drawer
//! fixture, the request builder and the outcome and tunnel readers.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{conflict_proposal_digests, AtomicConflictProposalRequest, DrawerStore, FiledConflictProposalOutcome};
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

pub(super) const PROPOSED: &str = "proposed";

#[derive(Debug, Clone, Copy)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// Field order is drop order: `store` closes before `_scratch` removes the
/// directory that holds the SQLite file.
pub(super) struct Fixture {
    pub(super) store: Arc<dyn DrawerStore>,
    /// Four drawers in one room: `[a, b, c, d]`, pairs `P1 = (a, b)` and `P2 = (c, d)`.
    pub(super) drawers: [Drawer; 4],
    pub(super) _scratch: ScratchDir,
}

pub(super) fn open_fixture(backend: Backend) -> Fixture {
    let scratch = ScratchDir::new("atomic-batch");
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::Sqlite => Arc::new(SqliteDrawerStore::from_path(&scratch.file("atomic_batch.db"), NOW, None, 5.0).unwrap()),
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
    };
    let storage = store.storage().expect("storage must be available");
    let nodes = NodeStore::new(storage, None);
    let root = nodes.create_root("Estate", NOW).unwrap();
    let wing = nodes.create_node("Wing", root.id, NOW).unwrap();
    let room = nodes.create_node("Room", wing.id, NOW).unwrap();
    let room_id = room.id.to_string();
    let drawers = ["a", "b", "c", "d"].map(|label| {
        let mut drawer = Drawer::new(Uuid::new_v4().to_string(), &format!("{label} evidence"), &room_id, "test", NOW, "test-model");
        drawer.udc_code = "001".to_owned();
        store.add_drawer(&drawer, NOW).unwrap();
        drawer
    });
    Fixture { store, drawers, _scratch: scratch }
}

pub(super) fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    false
}

/// The hunt's canonical pair spelling: both ids lowercased, sorted, joined by a double bar.
fn pair_key(source: &Drawer, target: &Drawer) -> String {
    let mut ordered = [source.id.to_lowercase(), target.id.to_lowercase()];
    ordered.sort();
    format!("{}||{}", ordered[0], ordered[1])
}

/// A fixture request using fresh rows and the Rust digest helper.
/// Different evidence strings give this fixture different replay identities.
pub(super) fn request(source: &Drawer, target: &Drawer, evidence: &str) -> AtomicConflictProposalRequest {
    let pair_key = pair_key(source, target);
    let renewal_identity = format!("tier1:{pair_key}:{evidence}");
    let (source_digest, evidence_digest) = conflict_proposal_digests(source, target, 1, &renewal_identity);
    AtomicConflictProposalRequest {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key,
        tier: 1,
        label: format!("{renewal_identity} proposed contradiction"),
        renewal_identity,
        replay_identity: format!("aria-v2:{evidence}"),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    }
}

/// Changes a drawer's content after its request was built, so every request that
/// binds the drawer's digest no longer matches the fresh row.
pub(super) fn edit_content(fixture: &Fixture, drawer: &Drawer) {
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([("content".to_owned(), TypedValue::Text("edited after analysis".to_owned()))]);
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer.id.clone()));
    let updated = storage.row_store().update("drawers", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must edit exactly the named drawer");
}

pub(super) fn contradiction_tunnels(fixture: &Fixture) -> Vec<Tunnel> {
    fixture.store.all_tunnels().unwrap().into_iter().filter(|t| t.kind == TunnelKind::Contradicts).collect()
}

pub(super) fn tunnel_between(fixture: &Fixture, source: &Drawer, target: &Drawer) -> Tunnel {
    contradiction_tunnels(fixture)
        .into_iter()
        .find(|t| t.source_drawer_id.as_deref() == Some(source.id.as_str()) && t.target_drawer_id.as_deref() == Some(target.id.as_str()))
        .expect("a contradiction tunnel for the pair")
}

pub(super) fn created(tunnel: &Tunnel) -> FiledConflictProposalOutcome {
    FiledConflictProposalOutcome::Created { tunnel_id: tunnel.id.clone(), lifecycle: PROPOSED.to_owned() }
}
