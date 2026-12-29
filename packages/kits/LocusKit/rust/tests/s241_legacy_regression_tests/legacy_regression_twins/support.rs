//! Shared fixtures for the Swift-named twins: the Swift fixture's request, the
//! drawer column edit, the withdrawn-row seeding and the recording decline policies.

use std::collections::BTreeMap;
use std::sync::Mutex;
use locus_kit::drawer_store::{conflict_proposal_digests, AtomicConflictProposalRequest};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::TunnelKind;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::{Column, TypedValue};
use super::super::support::{WITHDRAWN_RAW, Fixture, Calls, pair_key};

/// The Swift fixture's renewal identity, which is also its display label.
const SWIFT_RENEWAL: &str = "tier2:negation_asymmetry@1";
/// The Swift fixture's second replay identity, carried by the withdrawn R@10 row.
pub(super) const SWIFT_REPLAY_TWO: &str = "aria-v2:0000000000000000000000000000000000000000000000000000000000000001";
/// The fixed actor the filer stamps on the rows it creates.
pub(super) const FILER_ACTOR: &str = "aria-v2-contradiction";

/// The two recording tests use separate buffers so they can run in parallel.
pub(super) static UNPREFIXED_CALLS: Calls = Mutex::new(Vec::new());
pub(super) static ORDER_CALLS: Calls = Mutex::new(Vec::new());

pub(super) fn record_unprefixed(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    UNPREFIXED_CALLS.lock().unwrap().push(history.to_vec());
    false
}

pub(super) fn record_order(_tier: u8, _renewal: &str, history: &[(Option<u8>, String)]) -> bool {
    ORDER_CALLS.lock().unwrap().push(history.to_vec());
    false
}

/// The Swift fixture's request for the pair, with the given replay identity and policy.
/// Its digests bind the rows as they are passed in.
pub(super) fn swift_request(
    fixture: &Fixture,
    replay: &str,
    decline: fn(u8, &str, &[(Option<u8>, String)]) -> bool,
) -> AtomicConflictProposalRequest {
    let (source_digest, evidence_digest) =
        conflict_proposal_digests(&fixture.source, &fixture.target, 2, SWIFT_RENEWAL);
    AtomicConflictProposalRequest {
        source_drawer_id: fixture.source.id.clone(),
        target_drawer_id: fixture.target.id.clone(),
        pair_key: pair_key(&fixture.source, &fixture.target),
        tier: 2,
        label: SWIFT_RENEWAL.to_owned(),
        renewal_identity: SWIFT_RENEWAL.to_owned(),
        replay_identity: replay.to_owned(),
        source_digest,
        evidence_digest,
        decline_suppresses: decline,
    }
}

/// Sets one column on the named drawer row, as a change after analysis.
pub(super) fn set_drawer_column(fixture: &Fixture, drawer_id: &str, column: &str, value: TypedValue) {
    let storage = fixture.store.storage().expect("storage must be available");
    let values = BTreeMap::from([(column.to_owned(), value)]);
    let predicate = StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(drawer_id.to_owned()));
    let updated = storage.row_store().update("drawers", values, &predicate).unwrap();
    assert_eq!(updated, 1, "fixture must edit exactly the named drawer");
}

/// Stores a withdrawn contradiction on the fixture's pair with the given id and filed time.
pub(super) fn seed_withdrawn_at(fixture: &Fixture, id: &str, label: &str, filed_at: i64) {
    let mut tunnel = Tunnel::new(
        id.to_owned(),
        "Wing".to_owned(), "Room".to_owned(), "Wing".to_owned(), "Room".to_owned(),
        label.to_owned(), "test".to_owned(), filed_at,
    );
    tunnel.kind = TunnelKind::Contradicts;
    tunnel.source_drawer_id = Some(fixture.source.id.clone());
    tunnel.target_drawer_id = Some(fixture.target.id.clone());
    tunnel.operational_bitmap = WITHDRAWN_RAW << 3;
    fixture.store.add_tunnel(&tunnel).unwrap();
}
