// codechi:test rit
use genius_locus_kit::{FederatedReadRefusalReason, GeniusLocusKitError};
use uuid::Uuid;
use locus_kit::filter::{Filter, RecallFrame};
use super::support::{make_grant, open_two_estate_coord_with_known_identity, NOW, NOW_F64};

// ---------------------------------------------------------------------------
// (a) Forged signature → InvalidGrantSignature
// ---------------------------------------------------------------------------

/// FED-SIG-01a: a grant with a non-empty forged signature is rejected at
/// the federated_recall boundary with InvalidGrantSignature.
///
/// The source estate has a real Ed25519 identity key in its manifest.
/// The grant is signed with 64 zero-bytes — a syntactically-valid length
/// but cryptographically invalid signature over any payload.
///
/// Mirrors Swift FED_SIG01_GrantSignatureTests.forgedSignatureIsRejectedAtFederatedRecallBoundary.
#[test]
fn fed_sig01a_forged_signature_rejected_at_federated_recall() {
    let (mut coord, src, req, _) = open_two_estate_coord_with_known_identity();
    let requester_uuid = Uuid::from_bytes(req.estate_uuid);
    let source_uuid = Uuid::from_bytes(src.estate_uuid);

    // 64 zero-bytes: syntactically valid Ed25519 signature length, but
    // cryptographically invalid over any payload.
    let forged_sig = vec![0x00u8; 64];
    let grant = make_grant(requester_uuid, forged_sig);

    coord
        .grant_store_mut(&src)
        .expect("grant store must be initialised for open estate")
        .insert(&grant)
        .expect("insert forged-signature grant");

    let result = coord.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        &src,
        &req,
        NOW_F64,
        NOW,
    );

    match result {
        Err(GeniusLocusKitError::CrossEstateReadRefused { source, requester, reason }) => {
            assert_eq!(source, source_uuid, "refusal must name the source estate");
            assert_eq!(requester, requester_uuid, "refusal must name the requester");
            assert_eq!(
                reason,
                FederatedReadRefusalReason::InvalidGrantSignature,
                "a forged (non-empty, invalid) signature must refuse with InvalidGrantSignature"
            );
        }
        other => panic!(
            "expected CrossEstateReadRefused with InvalidGrantSignature, got {:?}", other
        ),
    }
}
