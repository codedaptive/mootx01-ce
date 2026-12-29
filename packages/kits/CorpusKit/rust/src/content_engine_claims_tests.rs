// codechi:test rit
use super::desired_claim_keys;
use crate::error::CorpusKitError;
use std::collections::BTreeSet;
use synapsekit::VectorRepresentationKey;

/// Swift twin: releasedSlotGetsLaneZeroOnly; SPEC I-21.
#[test]
fn desired_claim_keys_released_slot_gets_lane_zero_only() {
    let desired = desired_claim_keys(
        &[("corpus-deterministic-v1".into(), "1.0.0".into())],
        false,
        &BTreeSet::from([VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0)]),
        |_| Ok(true),
    )
    .unwrap();

    assert_eq!(
        desired,
        BTreeSet::from([VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0)])
    );
}

/// Swift twin: heldLaneOneIsKeptWithoutAProbe; SPEC I-21.
#[test]
fn desired_claim_keys_held_lane_one_is_kept_without_a_probe() {
    let mut probed = Vec::new();
    let desired = desired_claim_keys(
        &[("corpus-deterministic-v1".into(), "1.0.0".into())],
        false,
        &BTreeSet::from([
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0),
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1),
        ]),
        |model_id| {
            probed.push(model_id.to_owned());
            Ok(true)
        },
    )
    .unwrap();

    assert_eq!(
        desired,
        BTreeSet::from([
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0),
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1),
        ])
    );
    assert!(probed.is_empty());
}

/// Swift twin: providerNewToAReleasedEstateGetsLaneOne; SPEC I-21.
#[test]
fn desired_claim_keys_provider_new_to_a_released_estate_gets_lane_one() {
    let desired = desired_claim_keys(
        &[
            ("corpus-deterministic-v1".into(), "1.0.0".into()),
            ("random-indexing-v1".into(), "1.1.0".into()),
        ],
        false,
        &BTreeSet::from([VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0)]),
        |model_id| Ok(model_id == "corpus-deterministic-v1"),
    )
    .unwrap();

    assert_eq!(
        desired,
        BTreeSet::from([
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0),
            VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 0),
            VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1),
        ])
    );
}

/// Swift twin: attachedModeClaimsLaneZeroForTheDefaultSlotOnly; SPEC I-21.
#[test]
fn desired_claim_keys_attached_mode_claims_lane_zero_for_the_default_slot_only() {
    let desired = desired_claim_keys(
        &[("a".into(), "1".into()), ("b".into(), "1".into())],
        true,
        &BTreeSet::new(),
        |_| Ok(false),
    )
    .unwrap();

    assert_eq!(
        desired,
        BTreeSet::from([
            VectorRepresentationKey::new("a", "1", 0),
            VectorRepresentationKey::new("a", "1", 1),
            VectorRepresentationKey::new("b", "1", 1),
        ])
    );
}

/// Swift twin: freshEstateClaimsBothLanes; SPEC I-21.
#[test]
fn desired_claim_keys_fresh_estate_claims_both_lanes() {
    let desired = desired_claim_keys(
        &[("corpus-deterministic-v1".into(), "1.0.0".into())],
        false,
        &BTreeSet::new(),
        |_| Ok(false),
    )
    .unwrap();

    assert_eq!(
        desired,
        BTreeSet::from([
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0),
            VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1),
        ])
    );
}

/// Swift twin: probeErrorPropagates; SPEC I-21.
#[test]
fn desired_claim_keys_probe_error_propagates() {
    let result = desired_claim_keys(
        &[("corpus-deterministic-v1".into(), "1.0.0".into())],
        false,
        &BTreeSet::new(),
        |_| Err(CorpusKitError::StoreUnavailable("probe failed".into())),
    );

    assert!(matches!(result, Err(CorpusKitError::StoreUnavailable(message)) if message == "probe failed"));
}
