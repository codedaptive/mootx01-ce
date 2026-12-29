// codechi:test rit
use genius_locus_kit::Grant;
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};
use super::support::{make_grant, open_two_estate_coord_with_known_identity, NOW, NOW_F64};

// ---------------------------------------------------------------------------
// (b) Correctly-signed grant → success
// ---------------------------------------------------------------------------

/// FED-SIG-01b: a grant signed with the granter's actual identity key
/// (matched to the manifest's registered public key) recalls successfully.
///
/// The source estate was opened with a pre-seeded ed25519_public_key derived
/// from IDENTITY_SEED. The grant is signed with the matching private key via
/// convergence_kit::LocalIdentity.sign(). This is the positive D9 path.
///
/// Mirrors Swift FED_SIG01_GrantSignatureTests.correctlySignedGrantRecallsSuccessfully.
#[test]
fn fed_sig01b_correctly_signed_grant_recalls_successfully() {
    let (mut coord, src, req, identity) = open_two_estate_coord_with_known_identity();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);

    // Build a grant and sign its canonical payload with the matching private key.
    // The public key corresponding to `identity` is what we pre-seeded into the
    // source estate's manifest — so verification at step 4.5 will succeed.
    let grant = {
        let unsigned = make_grant(requester_uuid, vec![]);
        let payload = unsigned.signing_payload();
        let sig = identity.sign(&payload).to_vec();
        Grant { signature: sig, ..unsigned }
    };

    coord
        .grant_store_mut(&src)
        .expect("grant store must be initialised for open estate")
        .insert(&grant)
        .expect("insert signed grant");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64,
        NOW,
    );

    assert!(
        result.is_ok(),
        "a grant signed with the estate's actual identity key must succeed at federated_recall; got {:?}",
        result.err()
    );
    let recall = result.unwrap();
    assert_eq!(
        Uuid::from_bytes(recall.source_handle.estate_uuid),
        Uuid::from_bytes(src.estate_uuid),
        "recall result must name the correct source estate"
    );
    assert!(
        !recall.grant.signature.is_empty(),
        "authorizing grant must carry a non-empty signature"
    );
}
