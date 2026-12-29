//! Shared fixtures for the S-241 filing tests: the two backends, the seeded
//! pair, the request builders, edge seeding and `stored_label`. Over 150 lines:
//! most items here are used by two or more test files, and the folder keeps one
//! support file.

use std::collections::BTreeMap;
use std::sync::Arc;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::{conflict_proposal_digests, AtomicConflictProposalOutcome, AtomicConflictProposalRequest, DrawerStore};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::node_store::NodeStore;
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use crate::scratch::ScratchDir;

/// 2023-11-14T22:13:20Z in milliseconds.
pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) const WITHDRAWN_RAW: i64 = 3;
pub(super) const LIVE_RAW: i64 = 0;
pub(super) const PROPOSED_RAW: i64 = 1;

/// The v1 marker the filer writes after the display label:
/// ` [locus-proposal:v1;replay=<lowercase hex of the replay identity>]`.
pub(crate) fn stored_label(label: &str, replay_identity: &str) -> String {
    format!("{label} [locus-proposal:v1;replay={}]", hex_text(replay_identity))
}

/// Lowercase hex of the UTF-8 bytes, written independently of the filer.
fn hex_text(text: &str) -> String {
    text.bytes().map(|byte| format!("{byte:02x}")).collect()
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// Field order is drop order: `store` closes before `_scratch` removes the directory.
/// `other_room` is a second active room under the same wing, the destination of a parent move.
pub(super) struct Fixture {
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) source: Drawer,
    pub(super) target: Drawer,
    pub(super) other_room: String,
    _scratch: ScratchDir,
}

pub(super) fn open(backend: Backend) -> Fixture {
    let scratch = ScratchDir::new("s241-filing");
    let store: Arc<dyn DrawerStore> = match backend {
        Backend::Sqlite => Arc::new(SqliteDrawerStore::from_path(&scratch.file("s241_filing.db"), NOW, None, 5.0).unwrap()),
        Backend::InMemory => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
    };
    let storage = store.storage().expect("storage must be available");
    let nodes = NodeStore::new(storage, None);
    let root = nodes.create_root("Estate", NOW).unwrap();
    let wing = nodes.create_node("Wing", root.id, NOW).unwrap();
    let room = nodes.create_node("Room", wing.id.clone(), NOW).unwrap();
    let room_id = room.id.to_string();
    // Same name under the same parent is the same node, so the second room is named apart.
    let other_room = nodes.create_node("Annex", wing.id.clone(), NOW).unwrap().id.to_string();
    // Letter-bearing ids guarantee that a case-only mutation changes the stored bytes.
    let [source, target] = [
        ("source", "aaaaaaaa-0000-4000-8000-000000000001"),
        ("target", "bbbbbbbb-0000-4000-8000-000000000002"),
    ].map(|(label, id)| {
        let mut drawer = Drawer::new(id.to_owned(), &format!("{label} evidence"), &room_id, "test", NOW, "test-model");
        drawer.udc_code = "001".to_owned();
        store.add_drawer(&drawer, NOW).unwrap();
        drawer
    });
    Fixture { store, source, target, other_room, _scratch: scratch }
}

pub(super) fn never_suppress(_tier: u8, _renewal: &str, _history: &[(Option<u8>, String)]) -> bool {
    false
}

pub(super) fn pair_key(source: &Drawer, target: &Drawer) -> String {
    let mut ordered = [source.id.to_lowercase(), target.id.to_lowercase()];
    ordered.sort();
    format!("{}||{}", ordered[0], ordered[1])
}

/// The hunt's request for one selection on the fixture pair. Digests come from the
/// fixture rows as they stand when this is called.
pub(super) fn request_for(fixture: &Fixture, evidence: &str) -> AtomicConflictProposalRequest {
    request_from(&fixture.source, &fixture.target, evidence)
}

/// The hunt's request for one selection on the given rows. The digests bind their
/// enumerated material as passed in; changing that encoded material makes the retained request stale.
pub(super) fn request_from(source: &Drawer, target: &Drawer, evidence: &str) -> AtomicConflictProposalRequest {
    let pair_key = pair_key(source, target);
    let renewal_identity = format!("tier2:{pair_key}:{evidence}");
    let (source_digest, evidence_digest) = conflict_proposal_digests(source, target, 2, &renewal_identity);
    AtomicConflictProposalRequest {
        source_drawer_id: source.id.clone(),
        target_drawer_id: target.id.clone(),
        pair_key,
        tier: 2,
        label: renewal_identity.clone(),
        renewal_identity,
        replay_identity: format!("aria-v2:{evidence}"),
        source_digest,
        evidence_digest,
        decline_suppresses: never_suppress,
    }
}

/// One stored tunnel to seed directly into the store. `tombstoned` is the tombstone
/// timestamp, when the edge carries one.
pub(super) struct Edge<'a> {
    pub(super) id: &'a str,
    pub(super) label: &'a str,
    pub(super) raw: i64,
    pub(super) tombstoned: Option<i64>,
    pub(super) filed_at: i64,
    pub(super) kind: TunnelKind,
    pub(super) endpoints: (String, String),
}

impl<'a> Edge<'a> {
    pub(super) fn contradiction(id: &'a str, label: &'a str, raw: i64, endpoints: (String, String)) -> Self {
        Edge { id, label, raw, tombstoned: None, filed_at: NOW, kind: TunnelKind::Contradicts, endpoints }
    }
}

pub(super) fn seed(fixture: &Fixture, edge: Edge) {
    let mut tunnel = Tunnel::new(
        edge.id.to_owned(),
        "Wing".to_owned(), "Room".to_owned(), "Wing".to_owned(), "Room".to_owned(),
        edge.label.to_owned(), "test".to_owned(), edge.filed_at,
    );
    tunnel.kind = edge.kind;
    tunnel.source_drawer_id = Some(edge.endpoints.0);
    tunnel.target_drawer_id = Some(edge.endpoints.1);
    tunnel.operational_bitmap = edge.raw << 3;
    tunnel.tombstoned_at = edge.tombstoned;
    fixture.store.add_tunnel(&tunnel).unwrap();
}

pub(super) fn forward(fixture: &Fixture) -> (String, String) {
    (fixture.source.id.clone(), fixture.target.id.clone())
}

pub(super) fn seed_on_pair(fixture: &Fixture, id: &str, label: &str, raw: i64) {
    seed(fixture, Edge::contradiction(id, label, raw, forward(fixture)));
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

/// Sets one column on the source drawer (`on_source`) or the target drawer row.
pub(super) fn set_drawer_column(fixture: &Fixture, on_source: bool, column: &str, value: TypedValue) {
    let drawer = if on_source { &fixture.source } else { &fixture.target };
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([(column.to_owned(), value)]);
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer.id.clone()));
    let updated = storage.row_store().update("drawers", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must edit exactly the named drawer");
}
