// codechi:test rit
// Grant signatures across a store round trip (R-22). Paired with the Swift
// `GrantMillisecondRoundTripTests`.
//
// The grant store keeps a grant's instants at millisecond precision
// (PERSISTENCEKIT_SPEC I-3), so a grant is issued with its instants already
// at the stored millisecond (`Grant::stored_instant`, applied by
// `issue_grant`). A grant issued at a `now` with digits below the millisecond
// then verifies after a SQLite round trip, and federation, which verifies the
// grant as read from the store, accepts it.

use convergence_kit::{verify_signature, LocalIdentity};
use genius_locus_kit::{CustodyMode, Grant, GrantLifetime, GrantScope, GrantStore, ReSharePermission};
use persistence_kit::timestamp::parse_iso8601;
use persistence_kit::storage::Storage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
use std::sync::Arc;
use uuid::Uuid;

fn sqlite_at(path: &std::path::Path) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite for the grant round trip"))
}

struct Cleanup(std::path::PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        let _ = std::fs::remove_file(format!("{}-wal", self.0.display()));
        let _ = std::fs::remove_file(format!("{}-shm", self.0.display()));
    }
}

/// Sign a grant issued at `issued_at` (Unix seconds), store it in a SQLite
/// file, reopen the file in a fresh storage, read the grant back and verify
/// its signature over the stored grant's payload.
fn verifies_after_round_trip(issued_at: f64) -> bool {
    let path = std::env::temp_dir().join(format!("glk-grant-ms-roundtrip-{}.sqlite", Uuid::new_v4()));
    let _cleanup = Cleanup(path.clone());
    let identity = LocalIdentity::from_secret([7u8; 32]);
    let mut grant = Grant {
        id: Uuid::new_v4(),
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        content_level: 3,
        lifetime: GrantLifetime::Permanent,
        custody_mode: CustodyMode::Mediated,
        re_share_permission: ReSharePermission::None,
        inference_remaining_budget: 1.0,
        issued_at,
        signature: Vec::new(),
    };
    grant.signature = identity.sign(&grant.signing_payload()).to_vec();

    {
        let writer = GrantStore::new(sqlite_at(&path)).expect("grant store over sqlite");
        writer.insert(&grant).expect("insert grant");
    }
    let reader = GrantStore::new(sqlite_at(&path)).expect("grant store over the reopened file");
    let stored = reader.get(grant.id).expect("read grant").expect("grant is stored");
    verify_signature(&stored.grant.signature, &stored.grant.signing_payload(), &identity.public_key_bytes())
}

#[test]
fn grant_millisecond_round_trip_aligned_instant_verifies() {
    // 2026-10-15T07:42:00.123Z, exactly as the store's codec rebuilds it.
    let issued_at = parse_iso8601("2026-10-15T07:42:00.123Z").expect("instant parses") as f64 / 1000.0;
    assert!(
        verifies_after_round_trip(issued_at),
        "a grant issued on a whole millisecond must verify after it is stored and read back"
    );
}

#[test]
fn grant_millisecond_round_trip_sub_millisecond_instants_verify_after_issue() {
    // Through `issue_grant`: `now`, the time-aging start and `until` all fall
    // between milliseconds. The decay start is stored in its own timestamp
    // column and signed in the custody token; `until` is signed in the
    // lifetime token.
    let (mut coordinator, source, requester, public_key) = two_estates_with_manifest_identity();
    let now = 1_792_050_120.123_456_7;
    let issued = coordinator
        .issue_grant(
            &source,
            genius_locus_kit::GrantOptions {
                grantee_estate_id: Uuid::from_bytes(requester.estate_uuid),
                scope: GrantScope::WholeEstate,
                custody_mode: CustodyMode::TimeAging(genius_locus_kit::DecayPolicy {
                    half_life_seconds: 3_600,
                    started_at: 1_792_050_119.987_654_3,
                    floor: 1,
                }),
                lifetime: GrantLifetime::Until(1_792_136_520.555_432_1),
                content_level: 0,
                re_share_permission: ReSharePermission::None,
            },
            now,
        )
        .expect("issue the grant")
        .grant;
    assert_eq!(issued.issued_at, 1_792_050_120.123, "issued at the stored millisecond");
    assert_eq!(issued.signature.len(), 64, "the coordinator signs at issue time");
    let store = coordinator.grant_store_mut(&source).expect("grant store");
    let stored = store.get(issued.id).expect("read the grant").expect("grant is stored");
    assert!(
        verify_signature(&stored.grant.signature, &stored.grant.signing_payload(), &public_key),
        "a grant whose instants fall between milliseconds must verify after it is stored and read back"
    );
}

/// A two-estate coordinator with a federating source; return its minted
/// manifest public key to verify signatures made by `issue_grant`.
fn two_estates_with_manifest_identity() -> (
    genius_locus_kit::EstateCoordinator,
    genius_locus_kit::EstateHandle,
    genius_locus_kit::EstateHandle,
    Vec<u8>,
) {
    use base64::Engine as _;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::OwnerCredentials;
    const NOW_SECS: i64 = 1_792_050_120;
    let source_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_SECS, None).unwrap());
    let requester_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_SECS, None).unwrap());
    let mut coordinator = genius_locus_kit::EstateCoordinator::new();
    let source = coordinator.open_with_federation(source_store, OwnerCredentials::new("source"), 0, 100, true).expect("open source");
    let requester = coordinator.open(requester_store, OwnerCredentials::new("requester"), 0, 100).expect("open requester");
    let public_key = base64::engine::general_purpose::STANDARD.decode(
        coordinator.estate_for(&source).unwrap().manifest().unwrap().ed25519_public_key.unwrap(),
    ).expect("decode the minted manifest public key");
    (coordinator, source, requester, public_key)
}

#[test]
fn grant_millisecond_round_trip_federated_recall_verifies() {
    use locus_kit::filter::{Filter, RecallFrame};
    let (mut coordinator, source, requester, public_key) = two_estates_with_manifest_identity();
    // 0.4567 ms past 2026-10-15T07:42:00.123Z.
    let now = 1_792_050_120.123_456_7;
    let issued = coordinator
        .issue_grant(
            &source,
            genius_locus_kit::GrantOptions {
                grantee_estate_id: Uuid::from_bytes(requester.estate_uuid),
                scope: GrantScope::WholeEstate,
                custody_mode: CustodyMode::HandedOver,
                lifetime: GrantLifetime::Permanent,
                content_level: 0,
                re_share_permission: ReSharePermission::None,
            },
            now,
        )
        .expect("issue the grant")
        .grant;
    assert_eq!(issued.signature.len(), 64);
    assert!(verify_signature(&issued.signature, &issued.signing_payload(), &public_key));

    // Federation reads the grant back from the store and verifies it.
    let recall = coordinator.federated_recall(
        RecallFrame::new(vec![Filter::Unconfirmed]), &source, &requester, now + 1.0, 1_792_050_121,
    );
    assert!(
        recall.is_ok(),
        "a grant issued between milliseconds must verify at federated_recall; got {:?}",
        recall.err()
    );
}
