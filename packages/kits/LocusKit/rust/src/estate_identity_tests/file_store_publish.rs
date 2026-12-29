// codechi:test zit
use super::support::{fake_store, federating, key_file, owner, private_folder, public_b64};
use crate::drawer_store::DrawerStore;
use crate::estate::{Estate, IdentityPosture};
use crate::estate_identity_key_store::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use crate::estate_types::EstateError;
use crate::test_scratch::ScratchDir;
use ed25519_dalek::SigningKey;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn file_store_failed_write_leaves_no_key_file_and_reopen_mints() {
    let scratch = ScratchDir::new("identity-failed-write");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let mut keys = FileEstateIdentityKeyStore::new(folder.clone());
    keys.set_test_before_write(|_| Err(std::io::Error::other("injected identity write failure")));

    let result = keys.store_private_key(&SigningKey::from_bytes(&[0x41; 32]), id);
    assert!(matches!(result, Err(EstateError::IdentityKeyStore(_))));
    let published = key_file(&folder, id).exists();
    let remaining = std::fs::read_dir(&folder).expect("identity folder").count();
    let (_fake, store) = fake_store(id);
    let reopened = Estate::open_with_federation(store.clone(), owner(), federating(&folder));
    assert!(
        !published,
        "failed write left a published key; reopen error: {:?}",
        reopened.as_ref().err()
    );
    assert_eq!(remaining, 0, "a failed write must remove its staging temp");

    let estate = reopened.expect("a following federating open mints and publishes");
    let signing = estate.signing_key().expect("minted signing key");
    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(public_b64(&signing).as_str()),
        "the minted private key matches the manifest"
    );
    assert!(
        keys.load_private_key(id).unwrap().expect("published key").as_bytes()
            == signing.as_bytes(),
        "the minted signing key is durably published"
    );
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "no staging temp remains");
}

/// Rust-only (no Swift file-store twin): a post-link unlink error leaves the
/// complete seed published, even though the store reports a custody error.
#[test]
fn file_store_post_link_failure_keeps_complete_published_key() {
    let scratch = ScratchDir::new("identity-post-link-live-key");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let seed = [0x42; 32];
    let path = key_file(&folder, id);
    let published_path = path.clone();
    let mut keys = FileEstateIdentityKeyStore::new(folder.clone());
    keys.set_test_after_link(move |temp_path| {
        assert!(published_path.is_file(), "the seam follows successful publication");
        assert!(temp_path.is_file(), "the seam precedes staging temp removal");
        Err(std::io::Error::other("injected post-link unlink failure"))
    });

    let result = keys.store_private_key(&SigningKey::from_bytes(&seed), id);
    assert!(matches!(
        result,
        Err(EstateError::IdentityKeyStore(message))
            if message.contains("delete staging temp: injected post-link unlink failure")
    ));
    assert!(path.is_file(), "post-link cleanup failure must leave the published key live");
    let on_disk = std::fs::read(&path).expect("published key after cleanup failure");
    assert_eq!(on_disk.len(), 32, "the published key is a complete seed");
    assert!(on_disk.as_slice() == seed, "the published key retains the supplied seed");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "real temp removal still runs");
}

/// Rust-only: a post-link error fails the first federating open with no manifest
/// public key but a live seed; the next open adopts it without minting or overwriting.
#[test]
fn federating_open_after_post_link_failure_adopts_published_key() {
    let scratch = ScratchDir::new("identity-post-link-adopt");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let mut keys = FileEstateIdentityKeyStore::new(folder.clone());
    keys.set_test_after_link(|_| Err(std::io::Error::other("injected post-link unlink failure")));
    let keys = Arc::new(keys);
    let (_fake, store) = fake_store(id);

    let first_open = Estate::open_with_federation(
        store.clone(), owner(), IdentityPosture::FederatingWithStore(keys),
    );
    assert!(
        matches!(first_open, Err(EstateError::IdentityKeyStore(_))),
        "a post-link cleanup error must fail the first federating open"
    );
    assert!(
        store.read_manifest().unwrap().ed25519_public_key.is_none(),
        "the failed first open must not publish a manifest public key"
    );
    let path = key_file(&folder, id);
    assert!(path.is_file(), "the failed first open must leave the published key live");
    let before = std::fs::read(&path).expect("published key after cleanup failure");
    assert_eq!(before.len(), 32, "the published key is a complete seed");
    let stored = SigningKey::from_bytes(
        before.as_slice().try_into().expect("published key is a 32-byte seed"),
    );

    let estate = Estate::open_with_federation(store.clone(), owner(), federating(&folder))
        .expect("the next federating open adopts the published key");

    assert_eq!(
        store.read_manifest().unwrap().ed25519_public_key.as_deref(),
        Some(public_b64(&stored).as_str()),
        "manifest public key is the post-link key's public half"
    );
    let after = std::fs::read(&path).expect("adopted key file");
    assert!(after == before, "adoption leaves the published key bytes unchanged");
    let signing = estate.signing_key().expect("signing key after post-link recovery");
    assert!(signing.as_bytes() == stored.as_bytes(), "signing uses the post-link seed without re-minting");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "adoption creates no staging temp");
}

/// Rust-only: a matching manifest also loads a key published by a failed store,
/// preserving both the manifest's public identity and the private seed.
#[test]
fn federating_open_after_post_link_failure_loads_key_matching_manifest() {
    let scratch = ScratchDir::new("identity-post-link-match");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let seed = [0x44; 32];
    let stored = SigningKey::from_bytes(&seed);
    let mut keys = FileEstateIdentityKeyStore::new(folder.clone());
    keys.set_test_after_link(|_| Err(std::io::Error::other("injected post-link unlink failure")));
    assert!(matches!(keys.store_private_key(&stored, id), Err(EstateError::IdentityKeyStore(_))));
    let before = std::fs::read(key_file(&folder, id)).expect("published key after cleanup failure");
    assert!(before.as_slice() == seed, "the failed store published the supplied seed");

    let (_fake, store) = fake_store(id);
    let public = public_b64(&stored);
    store.set_meta("ed25519_public_key", &public).expect("matching manifest public key");
    let estate = Estate::open_with_federation(store.clone(), owner(), federating(&folder))
        .expect("a matching manifest loads the published key");

    assert_eq!(store.read_manifest().unwrap().ed25519_public_key.as_deref(), Some(public.as_str()));
    let after = std::fs::read(key_file(&folder, id)).expect("matching key file");
    assert!(after == before, "matching-manifest open leaves the published key bytes unchanged");
    let signing = estate.signing_key().expect("signing key with matching manifest");
    assert!(signing.as_bytes() == &seed, "matching-manifest signing uses the post-link seed");
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "loading creates no staging temp");
}

#[test]
fn file_store_load_during_publish_reads_absent() {
    let scratch = ScratchDir::new("identity-load-during-publish");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let calls = Arc::new(AtomicUsize::new(0));
    let observed_calls = calls.clone();
    let reader = FileEstateIdentityKeyStore::new(folder.clone());
    let mut keys = FileEstateIdentityKeyStore::new(folder.clone());
    keys.set_test_before_write(move |created| {
        let loaded = reader.load_private_key(id);
        assert!(
            matches!(&loaded, Ok(None)),
            "a reader before publication must see absent, not a short key: {:?}",
            loaded.err()
        );
        let name = created.file_name().unwrap().to_str().unwrap();
        let prefix = format!(".{id}.key.");
        let suffix = name.strip_prefix(&prefix).and_then(|s| s.strip_suffix(".tmp"))
            .expect("staging name has the estate prefix and .tmp suffix");
        assert_eq!(suffix.len(), 16);
        assert!(suffix.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)));
        assert_eq!(std::fs::metadata(created).unwrap().len(), 0, "seam precedes write");
        #[cfg(unix)]
        assert_eq!(std::fs::metadata(created).unwrap().permissions().mode() & 0o777, 0o600);
        observed_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    });
    let key = SigningKey::from_bytes(&[0x51; 32]);
    keys.store_private_key(&key, id).expect("publish");
    assert_eq!(calls.load(Ordering::SeqCst), 1, "the observation seam ran");
    assert!(keys.load_private_key(id).unwrap().unwrap().as_bytes() == key.as_bytes());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "publish removes its temp");
}

#[test]
fn file_store_delete_sweeps_only_this_estates_staging_temps() {
    for has_key in [false, true] {
        let scratch = ScratchDir::new("identity-stale-temp");
        let folder = scratch.path().join("identity");
        private_folder(&folder);
        let id = Uuid::new_v4();
        let other = Uuid::new_v4();
        let keys = FileEstateIdentityKeyStore::new(folder.clone());
        if has_key {
            keys.store_private_key(&SigningKey::from_bytes(&[0x61; 32]), id).unwrap();
        }
        let stale_names = [
            format!(".{id}.key.0123456789abcdef.tmp"),
            format!(".{id}.key.fedcba9876543210.tmp"),
        ];
        for name in &stale_names {
            std::fs::write(folder.join(name), [0u8; 3]).unwrap();
        }
        let unrelated = [
            format!(".{other}.key.0123456789abcdef.tmp"),
            format!(".{id}.key.ABCDEF0123456789.tmp"),
            format!(".{id}.key.short.tmp"),
            format!("{id}.key.0123456789abcdef.tmp"),
            format!(".{id}.key.0123456789abcdef.tmp.extra"),
        ];
        for name in &unrelated {
            std::fs::write(folder.join(name), b"unrelated").unwrap();
        }
        if !has_key {
            assert!(matches!(keys.load_private_key(id), Ok(None)), "loads ignore temps");
        }

        keys.delete_private_key(id).expect("delete key and crash-left temps");
        assert!(!key_file(&folder, id).exists());
        for name in &stale_names {
            assert!(!folder.join(name).exists(), "crash-left temp must be swept");
        }
        for name in &unrelated {
            assert!(std::fs::read(folder.join(name)).unwrap() == b"unrelated");
        }
        keys.delete_private_key(id).expect("cleanup is idempotent");
    }
}

#[test]
fn file_store_delete_refuses_non_regular_staging_temps() {
    let scratch = ScratchDir::new("identity-temp-non-regular");
    let folder = scratch.path().join("identity");
    private_folder(&folder);
    let id = Uuid::new_v4();
    let keys = FileEstateIdentityKeyStore::new(folder.clone());
    let temp = folder.join(format!(".{id}.key.0123456789abcdef.tmp"));
    std::fs::create_dir(&temp).unwrap();
    assert!(matches!(keys.delete_private_key(id), Err(EstateError::IdentityKeyStore(_))));
    assert!(temp.is_dir(), "never unlink a non-regular temp entry");
    std::fs::remove_dir(&temp).unwrap();

    #[cfg(unix)]
    {
        let target = scratch.path().join("target");
        std::fs::write(&target, b"untouched").unwrap();
        std::os::unix::fs::symlink(&target, &temp).unwrap();
        assert!(matches!(keys.delete_private_key(id), Err(EstateError::IdentityKeyStore(_))));
        assert!(std::fs::symlink_metadata(&temp).unwrap().file_type().is_symlink());
        assert!(std::fs::read(&target).unwrap() == b"untouched");
    }
}
