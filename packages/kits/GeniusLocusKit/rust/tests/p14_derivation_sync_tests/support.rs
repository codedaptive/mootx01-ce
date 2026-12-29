// Shared setup for the P14 unit tests: the canonical payload read, the
// declared-state sweep helpers, the peer restart and no-echo check, the
// id respelling and the producer's quality profile.

use std::{collections::{BTreeMap, BTreeSet}, sync::atomic::Ordering};

use convergence_kit::{FederationSyncEngine, SyncEngine};
use genius_locus_kit::derivations::DerivationStore;
use persistence_kit::TypedValue;

use crate::p14_derivation_sync_support::*;

pub(super) fn canonical_payload(peer: &Peer, result_id: &str) -> Vec<u8> {
    let mut parts = rows(peer, "derivation_result_parts").into_iter().filter(|row|
        row.get("result_id") == Some(&TypedValue::Text(result_id.into())) &&
        row.get("artifact_id") == Some(&TypedValue::Text("canonical-facts-v1".into()))).collect::<Vec<_>>();
    assert!(!parts.is_empty());
    parts.sort_by_key(|row| match row.get("part_index") {
        Some(TypedValue::Int(index)) => *index, _ => panic!("missing artifact part index"),
    });
    parts.into_iter().flat_map(|row| match row.get("payload") {
        Some(TypedValue::Blob(bytes)) => bytes.clone(), _ => panic!("missing artifact payload"),
    }).collect()
}

// MARK: - spotlight-parse-defects-2 declared-state sweeps (G7, G8)
//
// These two sweeps reuse the P14 federation fixture (`produced` from
// p14_derivation_sync_support/produced.rs; `send`, `rows` and `visible` from
// p14_derivation_sync_support/transport.rs; `a_quality` here). Each raw in
// 0..64 gets its own fresh pair of peers, so no state leaks between raws.

/// Sweeps every state raw and keeps each raw's accept outcome. An `Err` is kept as
/// that raw's outcome and not unwrapped, so one raw's error does not hide the rest.
pub(super) fn sweep_outcomes<T>(outcome: impl Fn(i64) -> Result<T, String>) -> BTreeMap<i64, Result<T, String>> {
    (0..64).map(|raw| (raw, outcome(raw))).collect()
}

/// The raws whose recorded outcome is `Ok` and satisfies `admitted`.
pub(super) fn admitted_raws<T>(outcomes: &BTreeMap<i64, Result<T, String>>, admitted: impl Fn(&T) -> bool) -> BTreeSet<i64> {
    outcomes.iter().filter(|(_, outcome)| matches!(outcome, Ok(value) if admitted(value)))
        .map(|(raw, _)| *raw).collect()
}

/// Asserts the admitted raws equal the contract set. On disagreement the message
/// names each disagreeing raw with its recorded outcome, so a refusal and an `Err`
/// are told apart in the report.
pub(super) fn assert_declared_set<T: std::fmt::Debug>(group: &str, outcomes: &BTreeMap<i64, Result<T, String>>,
    admitted: &BTreeSet<i64>, expected: &BTreeSet<i64>) {
    let extra: Vec<i64> = admitted.difference(expected).copied().collect();
    let missing: Vec<i64> = expected.difference(admitted).copied().collect();
    let disagreeing: Vec<String> = extra.iter().chain(missing.iter())
        .map(|raw| format!("{raw} -> {:?}", outcomes[raw])).collect();
    assert!(extra.is_empty() && missing.is_empty(),
        "{group}: observed raws disagree with the contract. Admitted but not in contract: {extra:?}. \
         In contract but not admitted: {missing:?}. Outcomes of disagreeing raws: {disagreeing:?}.");
}

pub(super) fn restart(peer: &mut Peer) {
    peer.engine.disable().unwrap();
    peer.engine = FederationSyncEngine::new(peer.identity.clone(), peer.relay.clone());
    let configured = peer_manifest(peer);
    peer.engine.enable(configured, peer.sync_storage.clone()).unwrap();
}
pub(super) fn assert_no_echo(peer: &mut Peer) {
    assert!(rows(peer, "_fed_outbox").is_empty(), "receiver acceptance must not enqueue artifacts");
    assert_eq!(peer.engine.push().unwrap().pushed, 0);
    assert_eq!(peer.extractor.calls.load(Ordering::SeqCst), 0, "receiver never runs inference");
}

/// Re-files `peer`'s row for `source_id` under the id's uppercase spelling (the
/// one the Swift port writes), so the received result's lowercase source id and
/// its facts' `sourceDrawerID` name a row held in the other spelling.
pub(super) fn respell_source(peer: &Peer, source_id: &str) {
    let upper = source_id.to_uppercase();
    assert_ne!(upper, source_id, "the fixture's source id has hex letters");
    let held = TypedValue::Text(source_id.to_string());
    let mut values = rows(peer, "drawers").into_iter().find(|row| row.get("id") == Some(&held)).unwrap().values;
    values.insert("id".into(), TypedValue::Text(upper));
    let store = peer.storage.row_store();
    let column = persistence_kit::Column::new("drawers", "id");
    assert_eq!(store.delete("drawers", &persistence_kit::StoragePredicate::Eq(column, held)).unwrap(), 1);
    store.insert("drawers", values).unwrap();
}

/// The quality profile of a result the producer holds.
pub(super) fn a_quality(a: &Peer, result_id: &str) -> String {
    DerivationStore::new(a.storage.clone()).result(result_id).unwrap().unwrap().quality_profile_id
}
