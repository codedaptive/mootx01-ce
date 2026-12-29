// codechi:test rit
// The per-result quality rank stays local to each device.

use genius_locus_kit::{
    derivation_receiver::DerivationReceiverPolicies,
    derivations::DerivationDisposition};
use persistence_kit::TypedValue;

use crate::p14_derivation_sync_support::*;

use super::support::assert_no_echo;

/// This device's acceptance rank for `result_id`, None when it never ranked it.
fn stored_rank(peer: &Peer, result_id: &str) -> Option<i64> {
    rows(peer, "derivation_results").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(result_id.into())))
        .and_then(|row| match row.get("quality_rank") { Some(TypedValue::Int(rank)) => Some(*rank), _ => None })
}

/// The per-result quality rank never syncs: each device stores its own
/// acceptance's rank, and recording it echoes nothing. Swift twin:
/// `qualityRankStaysLocalToEachDevice`.
#[test]
fn quality_rank_stays_local_to_each_device() {
    let (mut a, mut b, _source_id, result_id, policies) = produced();
    assert_eq!(stored_rank(&a, &result_id), Some(1), "the producer's acceptance ranked it 1");
    let mut sequence = 0;
    send_all(&mut a, &mut b, &mut sequence);
    assert!(rows(&b, "derivation_results").iter().any(|row| row.get("id") == Some(&TypedValue::Text(result_id.clone()))));
    assert_eq!(stored_rank(&b, &result_id), None, "the producer's rank is stripped in transit");
    let mut accepted = policies.accepted.clone();
    accepted[0].quality_ranks.values_mut().for_each(|rank| *rank = 7);
    let receiver = DerivationReceiverPolicies::new(accepted, vec![]);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &receiver,NOW).unwrap(),
        DerivationDisposition::Accepted);
    assert_eq!(stored_rank(&b, &result_id), Some(7), "the receiver records its own policy's rank");
    assert_eq!(stored_rank(&a, &result_id), Some(1));
    assert_no_echo(&mut b);
}

/// A quality rank a peer sends on a row's first arrival (an older or hostile
/// sender ships the column) never reaches the stored rank. The later re-send
/// only checks that an append-only re-arrival leaves the row alone. Swift twin:
/// `peerSentQualityRankIsDropped`.
#[test]
fn a_peer_sent_quality_rank_never_reaches_the_stored_rank() {
    let (mut a, mut b, _source_id, result_id, policies) = produced();
    let mut sequence = 0;
    let mut row = rows(&a, "derivation_results").into_iter()
        .find(|row| row.get("id") == Some(&TypedValue::Text(result_id.clone()))).unwrap();
    row.values.insert("quality_rank".into(), TypedValue::Int(99));
    send_rows(&mut a, &mut b, "derivation_results", vec![row.clone()], &mut sequence);
    assert_eq!(stored_rank(&b, &result_id), None, "the inbound rank is stripped");
    send_all(&mut a, &mut b, &mut sequence);
    let mut accepted = policies.accepted.clone();
    accepted[0].quality_ranks.values_mut().for_each(|rank| *rank = 7);
    let receiver = DerivationReceiverPolicies::new(accepted, vec![]);
    assert_eq!(b.coordinator.accept_transferred_derivation(&b.handle, &result_id, &receiver,NOW).unwrap(),
        DerivationDisposition::Accepted);
    send_rows(&mut a, &mut b, "derivation_results", vec![row], &mut sequence);
    assert_eq!(stored_rank(&b, &result_id), Some(7), "a re-arrival leaves this device's rank alone");
}
