// Shared harness for the FED-SIG-01 suites: a two-estate coordinator whose
// source estate carries a known identity key, and a grant builder.

use base64::Engine as _;
use genius_locus_kit::{
    CustodyMode, EstateCoordinator, Grant, GrantLifetime, GrantScope, ReSharePermission,
};
use std::sync::Arc;
use uuid::Uuid;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const NOW_F64: f64 = 1_700_000_000.0;

// ---------------------------------------------------------------------------
// Shared harness
// ---------------------------------------------------------------------------

/// Open a two-estate coordinator where the SOURCE estate has its
/// ed25519_public_key seeded from a KNOWN keypair (controlled by the test).
///
/// Returns (coord, src, req, local_identity) where `local_identity` is the
/// convergence_kit::LocalIdentity whose signing key corresponds to the public
/// key registered in the source estate's manifest. Use it to produce valid
/// grant signatures for test (b).
pub(super) fn open_two_estate_coord_with_known_identity() -> (
    EstateCoordinator,
    genius_locus_kit::EstateHandle,
    genius_locus_kit::EstateHandle,
    convergence_kit::LocalIdentity,
) {
    // Use a fixed 32-byte seed so the test is deterministic.
    const IDENTITY_SEED: [u8; 32] = [0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02, 0x03, 0x04,
                                     0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
                                     0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14,
                                     0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C];

    let local_identity = convergence_kit::LocalIdentity::from_secret(IDENTITY_SEED);
    let pub_key_bytes = local_identity.public_key_bytes();
    let b64 = base64::engine::general_purpose::STANDARD;
    let pub_key_b64 = b64.encode(pub_key_bytes);

    // Source estate: pre-seed the manifest's ed25519_public_key so the
    // estate's registered identity key matches our known keypair.
    // estate::from_manifest skips key generation when ed25519_public_key
    // is already present, so the estate uses our pre-seeded key.
    let src_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    src_store
        .set_meta("ed25519_public_key", &pub_key_b64)
        .expect("pre-seed source estate public key");

    // Requester estate: ordinary fresh estate (no identity control needed).
    let req_store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());

    let mut coord = EstateCoordinator::new();
    let src = coord
        .open(src_store, OwnerCredentials::new("source"), 0, 100)
        .expect("open source");
    let req = coord
        .open(req_store, OwnerCredentials::new("requester"), 0, 100)
        .expect("open requester");

    (coord, src, req, local_identity)
}

/// Build a grant with the given signature bytes for direct insertion into
/// the grant store, bypassing the issue_grant signing path. Uses HandedOver
/// custody mode (mode 2) so federated_recall does not need a scope-key vault
/// entry — the custody gate passes through immediately, isolating the
/// signature check as the only gate under test.
pub(super) fn make_grant(grantee_uuid: Uuid, signature: Vec<u8>) -> Grant {
    Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: grantee_uuid,
        scope: GrantScope::WholeEstate,
        content_level: 0,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::HandedOver,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1.0,
        issued_at: NOW_F64,
        signature,
    }
}
