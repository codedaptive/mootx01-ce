// codechi:test rit
// R-219: coordinator identity custody, signing, and explicit disposal.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine as _;
use genius_locus_kit::{
    CustodyMode, EstateCoordinator, EstateHandle, GeniusLocusKitError, Grant,
    GrantError, GrantLifetime, GrantOptions, GrantScope, ReSharePermission, ScopeKeyVault,
};
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use locus_kit::estate::Estate;
use locus_kit::{
    EstateIdentityKeyStore, FileEstateIdentityKeyStore,
    IdentityKeyUnavailableReason, SigningKey,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{EstateError, OwnerCredentials};
use uuid::Uuid;
use zeroize::Zeroizing;

const NOW: i64 = 1_792_050_120;
const NOW_F64: f64 = 1_792_050_120.123_456_7;

struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("glk-r219-{}", Uuid::new_v4()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn identity(&self) -> PathBuf { self.0.join("identity") }
    fn store(&self) -> Arc<dyn DrawerStore> {
        Arc::new(SqliteDrawerStore::from_path(
            self.0.join("estate.sqlite").to_str().unwrap(), NOW, None, 5.0,
        ).unwrap())
    }
}
impl Drop for Scratch {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

fn owner() -> OwnerCredentials { OwnerCredentials::new("r219-owner") }
fn options(grantee_estate_id: Uuid) -> GrantOptions {
    GrantOptions {
        grantee_estate_id, scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver, lifetime: GrantLifetime::Permanent,
        content_level: 0, re_share_permission: ReSharePermission::None,
    }
}
fn params(lifetime: EstateLifetime) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: "R-219".into(), kind: EstateKind::LocusOnly,
        zoom_window_low: 0, zoom_window_high: 100,
        framework_profile: "KnowledgeWork".into(), sync_mode: SyncMode::None, lifetime,
    }
}
/// Provisions the scratch estate. The classifier's token is taken on the
/// absent database file, before the drawer store creates it.
fn provision(coord: &mut EstateCoordinator, scratch: &Scratch, lifetime: EstateLifetime)
    -> Result<EstateHandle, GeniusLocusKitError>
{
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(&scratch.0.join("estate.sqlite"))
        .expect("classify the estate path")
        .expect("an absent estate file is new");
    let store = scratch.store();
    let storage = store.storage().unwrap();
    coord.provision(new_database, store, storage, None, owner(), params(lifetime),
        vec![corpus_kit::EmbeddingModelConfig::Deterministic])
}
fn payload(grant: &Grant) -> Vec<u8> {
    Grant::canonical_payload(grant.id, grant.grantee_estate_id, &grant.scope,
        grant.content_level, &grant.lifetime, &grant.custody_mode,
        &grant.re_share_permission, EstateCoordinator::INITIAL_INFERENCE_BUDGET, grant.issued_at)
}
fn public_key(coord: &EstateCoordinator, handle: &EstateHandle) -> Vec<u8> {
    let manifest = coord.estate_for(handle).unwrap().manifest().unwrap();
    base64::engine::general_purpose::STANDARD.decode(manifest.ed25519_public_key.unwrap()).unwrap()
}
fn assert_signing_error(coord: &mut EstateCoordinator, handle: &EstateHandle, expected: EstateError) {
    assert_eq!(coord.issue_grant(handle, options(Uuid::new_v4()), NOW_F64).unwrap_err(),
        GrantError::SigningKeyUnavailable(expected.to_string()));
    assert!(coord.grant_store(handle).unwrap().active(NOW_F64).unwrap().is_empty());
}

#[test]
fn issue_grant_signs_with_manifest_identity_and_federated_recall_accepts_it() {
    let mut coord = EstateCoordinator::new();
    let source = coord.open_with_federation(
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()), owner(), 0, 100, true,
    ).unwrap();
    let requester = coord.open(
        Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()), owner(), 0, 100,
    ).unwrap();
    let issued = coord.issue_grant(&source, options(Uuid::from_bytes(requester.estate_uuid)), NOW_F64).unwrap();
    assert_eq!(issued.grant.signature.len(), 64);
    assert!(convergence_kit::verify_signature(&issued.grant.signature, &payload(&issued.grant), &public_key(&coord, &source)));
    use locus_kit::filter::{Filter, RecallFrame};
    coord.federated_recall(RecallFrame::new(vec![Filter::Unconfirmed]), &source, &requester,
        NOW_F64 + 1.0, NOW + 1).expect("issued signature passes the existing two-estate verification path");
}

#[test]
fn issue_grant_without_federation_reports_not_federating_verbatim() {
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()), owner(), 0, 100).unwrap();
    let id = Uuid::from_bytes(handle.estate_uuid);
    let expected = EstateError::IdentityKeyUnavailable { estate_id: id, reason: IdentityKeyUnavailableReason::NotFederating };
    assert_eq!(expected.to_string(), format!("estate {id} was opened without federation; it has no signing identity"));
    assert_signing_error(&mut coord, &handle, expected);
}

#[test]
fn issue_grant_with_absent_key_reports_locus_error_verbatim() {
    let scratch = Scratch::new();
    let store = scratch.store();
    let mut coord = EstateCoordinator::new().with_identity_folder(scratch.identity());
    let handle = coord.open_with_federation(store.clone(), owner(), 0, 100, true).unwrap();
    let id = Uuid::from_bytes(handle.estate_uuid);
    coord.close(&handle).unwrap();
    let mut reopened = EstateCoordinator::new().with_identity_folder(scratch.0.join("empty-identity"));
    let handle = reopened.open_with_federation(store, owner(), 0, 100, true).unwrap();
    assert_signing_error(&mut reopened, &handle, EstateError::IdentityKeyUnavailable {
        estate_id: id, reason: IdentityKeyUnavailableReason::Absent,
    });
}

#[test]
fn issue_grant_with_mismatched_key_reports_locus_error_verbatim() {
    let scratch = Scratch::new();
    let store = scratch.store();
    let mut coord = EstateCoordinator::new().with_identity_folder(scratch.identity());
    let handle = coord.open_with_federation(store.clone(), owner(), 0, 100, true).unwrap();
    let id = Uuid::from_bytes(handle.estate_uuid);
    let manifest_public_key = store.read_manifest().unwrap().ed25519_public_key.unwrap();
    coord.close(&handle).unwrap();
    let other_folder = scratch.0.join("other-identity");
    let key_store = FileEstateIdentityKeyStore::new(other_folder.clone());
    let other_id = Uuid::new_v4();
    let other_key = SigningKey::from_bytes(&[0xA7; 32]);
    key_store.store_private_key(&other_key, other_id).unwrap();
    // Plant another estate's key under this estate's UUID without changing its manifest.
    std::fs::copy(other_folder.join(format!("{other_id}.key")), other_folder.join(format!("{id}.key"))).unwrap();
    let stored_public_key = base64::engine::general_purpose::STANDARD.encode(other_key.verifying_key().to_bytes());
    let mut reopened = EstateCoordinator::new().with_identity_folder(other_folder);
    let handle = reopened.open_with_federation(store, owner(), 0, 100, true).unwrap();
    assert_signing_error(&mut reopened, &handle, EstateError::IdentityKeyUnavailable {
        estate_id: id, reason: IdentityKeyUnavailableReason::Mismatch { manifest_public_key, stored_public_key },
    });
}

#[test]
fn durable_federating_provision_requires_identity_folder() {
    let scratch = Scratch::new();
    let mut coord = EstateCoordinator::new();
    assert!(matches!(provision(&mut coord, &scratch, EstateLifetime::Durable),
        Err(GeniusLocusKitError::IdentityFolderRequired)));
    assert_eq!(coord.open_estate_count(), 0);
}

#[test]
fn durable_federating_provision_writes_32_byte_identity_key_in_host_folder() {
    let scratch = Scratch::new();
    let mut coord = EstateCoordinator::new().with_identity_folder(scratch.identity());
    let handle = provision(&mut coord, &scratch, EstateLifetime::Durable).unwrap();
    let path = scratch.identity().join(format!("{}.key", Uuid::from_bytes(handle.estate_uuid)));
    assert_eq!(std::fs::metadata(path).unwrap().len(), 32);
}

#[test]
fn ephemeral_sqlite_provision_without_identity_folder_signs() {
    let scratch = Scratch::new();
    let mut coord = EstateCoordinator::new();
    let handle = provision(&mut coord, &scratch, EstateLifetime::Ephemeral).unwrap();
    let issued = coord.issue_grant(&handle, options(Uuid::new_v4()), NOW_F64).unwrap();
    assert_eq!(issued.grant.signature.len(), 64);
    assert!(convergence_kit::verify_signature(&issued.grant.signature, &payload(&issued.grant), &public_key(&coord, &handle)));
    assert!(!scratch.identity().exists());
}

#[test]
fn dispose_identity_key_deletes_key_and_crash_left_temp_and_accepts_missing_key() {
    let scratch = Scratch::new();
    let folder = scratch.identity();
    let id = Uuid::new_v4();
    FileEstateIdentityKeyStore::new(folder.clone()).store_private_key(&SigningKey::from_bytes(&[9; 32]), id).unwrap();
    let temp = folder.join(format!(".{id}.key.0123456789abcdef.tmp"));
    std::fs::write(&temp, [9; 32]).unwrap();
    EstateCoordinator::dispose_estate_identity_key(id, &folder).unwrap();
    assert!(!folder.join(format!("{id}.key")).exists());
    assert!(!temp.exists());
    EstateCoordinator::dispose_estate_identity_key(id, &folder).unwrap();
    // A crash before publication leaves only a temp, still subject to disposal.
    std::fs::write(&temp, [9; 32]).unwrap();
    EstateCoordinator::dispose_estate_identity_key(id, &folder).unwrap();
    assert!(!temp.exists());
}

#[test]
fn dispose_identity_key_does_not_create_absent_folder() {
    let scratch = Scratch::new();
    EstateCoordinator::dispose_estate_identity_key(Uuid::new_v4(), &scratch.identity()).unwrap();
    assert!(!scratch.identity().exists());
}

fn assert_disposal_store_error_unchanged(id: Uuid, folder: &Path) {
    let expected = FileEstateIdentityKeyStore::new(folder.to_path_buf()).delete_private_key(id).unwrap_err();
    let actual = EstateCoordinator::dispose_estate_identity_key(id, folder).unwrap_err();
    assert!(matches!(actual, EstateError::IdentityKeyStore(_)));
    assert_eq!(actual, expected);
}

#[test]
fn dispose_identity_key_returns_regular_file_folder_error_unchanged() {
    let scratch = Scratch::new();
    std::fs::write(scratch.identity(), b"not a folder").unwrap();
    assert_disposal_store_error_unchanged(Uuid::new_v4(), &scratch.identity());
}

#[cfg(unix)]
#[test]
fn dispose_identity_key_returns_symlink_folder_error_unchanged() {
    let scratch = Scratch::new();
    std::os::unix::fs::symlink(&scratch.0, scratch.identity()).unwrap();
    assert_disposal_store_error_unchanged(Uuid::new_v4(), &scratch.identity());
}

fn hex_bytes(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

#[test]
fn issue_grant_signs_with_planted_fixture_key_verifiable_by_fixture_public_key() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../Tests/Fixtures/grant_signing_tokens.json")).unwrap();
    let seed = Zeroizing::new(hex_bytes(fixture["seed_hex"].as_str().unwrap()));
    let seed_array = Zeroizing::new(<[u8; 32]>::try_from(seed.as_slice()).unwrap());
    let key = SigningKey::from_bytes(&seed_array);
    let fixture_public_key = hex_bytes(fixture["public_key_hex"].as_str().unwrap());
    let scratch = Scratch::new();
    let store = scratch.store();
    Estate::create(store.clone(), owner(), None).unwrap();
    let id = Uuid::parse_str(&store.read_manifest().unwrap().estate_uuid).unwrap();
    FileEstateIdentityKeyStore::new(scratch.identity()).store_private_key(&key, id).unwrap();
    let mut coord = EstateCoordinator::new().with_identity_folder(scratch.identity());
    let handle = coord.open_with_federation(store, owner(), 0, 100, true).unwrap();
    assert_eq!(public_key(&coord, &handle), fixture_public_key);
    let issued = coord.issue_grant(&handle,
        options(Uuid::parse_str(fixture["grantee_estate_id"].as_str().unwrap()).unwrap()), NOW_F64).unwrap();
    assert_eq!(issued.grant.signature.len(), 64);
    assert!(convergence_kit::verify_signature(&issued.grant.signature, &payload(&issued.grant), &fixture_public_key));
    let expected_scope_key = ScopeKeyVault::new().issue(&issued.grant, seed.as_slice()).unwrap();
    assert!(issued.scope_key == expected_scope_key, "signing and HKDF use the same estate seed");
}
