// codechi:test rit
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};
use super::support::{make_grant, open_two_estate_coord_with_known_identity, NOW, NOW_F64};

// ---------------------------------------------------------------------------
// (c) Empty (legacy) signature → allowed on local I-13 path
// ---------------------------------------------------------------------------

/// FED-SIG-01c: a grant with an empty signature is allowed on the local
/// in-process path (I-13 invariant — no network crossing, both estates open
/// in the same coordinator) with a logged warning. D9 migration posture for
/// grants that predate the Ed25519 signing scheme.
///
/// Mirrors Swift FED_SIG01_GrantSignatureTests.emptySignatureAllowedOnLocalInProcessPath.
#[test]
fn fed_sig01c_empty_signature_allowed_on_local_i13_path() {
    let (mut coord, src, req, _) = open_two_estate_coord_with_known_identity();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    // Empty signature: `signature.is_empty()` is true. Step 4.5 logs a warning
    // and allows the read — D9 migration posture for legacy pre-signing grants.
    let unsigned_grant = make_grant(requester_uuid, vec![]);

    coord
        .grant_store_mut(&src)
        .expect("grant store must be initialised for open estate")
        .insert(&unsigned_grant)
        .expect("insert legacy unsigned grant");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64,
        NOW,
    );

    assert!(
        result.is_ok(),
        "empty signature (legacy pre-signing grant) must be allowed on the local I-13 path; got {:?}",
        result.err()
    );
    let recall = result.unwrap();
    assert!(
        recall.grant.signature.is_empty(),
        "the authorizing legacy grant must carry an empty signature"
    );
    assert_eq!(
        Uuid::from_bytes(recall.source_handle.estate_uuid),
        Uuid::from_bytes(src.estate_uuid),
        "recall result names the correct source estate"
    );
}
