// codechi:test zit
use super::support::{key_file, private_folder};
use crate::estate_identity_key_store::{EstateIdentityKeyStore, FileEstateIdentityKeyStore};
use crate::estate_types::EstateError;
use crate::test_scratch::ScratchDir;
use ed25519_dalek::SigningKey;
use getrandom::SysRng;
use rand_core::UnwrapErr;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use uuid::Uuid;

// MARK: - File store custody (ESTATEENCRYPTION_SPEC § 8.2, § 8.3)

/// A stored key is a regular file named `<uuid>.key`, mode 0600, exactly 32 bytes.
#[cfg(unix)]
#[test]
fn file_store_file_is_created_mode_0600() {
    let scratch = ScratchDir::new("file-store-mode-file");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let key = SigningKey::generate(&mut UnwrapErr(SysRng));
    FileEstateIdentityKeyStore::new(folder.clone())
        .store_private_key(&key, id)
        .expect("store");

    let meta = std::fs::metadata(key_file(&folder, id)).expect("key file");
    assert!(meta.is_file(), "the key is a regular file");
    assert_eq!(meta.permissions().mode() & 0o777, 0o600, "key file mode");
    assert_eq!(meta.len(), 32, "key file is the 32-byte seed");
}

/// A folder the store creates is mode 0700.
#[cfg(unix)]
#[test]
fn file_store_folder_is_created_mode_0700() {
    let scratch = ScratchDir::new("file-store-mode-folder");
    let folder = scratch.path().join("identity");
    assert!(!folder.exists(), "the folder starts absent");
    let id = Uuid::new_v4();
    let key = SigningKey::generate(&mut UnwrapErr(SysRng));
    FileEstateIdentityKeyStore::new(folder.clone())
        .store_private_key(&key, id)
        .expect("store creates the folder");

    let meta = std::fs::metadata(&folder).expect("folder");
    assert!(meta.is_dir(), "the identity folder is a directory");
    assert_eq!(meta.permissions().mode() & 0o777, 0o700, "folder mode");
}

/// A second store for the same UUID is refused with IdentityKeyExists, and the
/// first key's bytes are untouched.
#[test]
fn file_store_second_store_is_refused_and_bytes_unchanged() {
    let scratch = ScratchDir::new("file-store-second");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let store = FileEstateIdentityKeyStore::new(folder.clone());
    let first = SigningKey::generate(&mut UnwrapErr(SysRng));
    let second = SigningKey::generate(&mut UnwrapErr(SysRng));
    store.store_private_key(&first, id).expect("first store");
    let before = std::fs::read(key_file(&folder, id)).expect("key file");

    let err = store
        .store_private_key(&second, id)
        .expect_err("a second store must be refused");
    assert!(
        matches!(&err, EstateError::IdentityKeyExists { estate_id } if *estate_id == id),
        "the refusal is IdentityKeyExists for the estate"
    );
    assert_eq!(
        err.to_string(),
        format!("estate {id} already has a stored identity key"),
        "IdentityKeyExists Display text"
    );
    let after = std::fs::read(key_file(&folder, id)).expect("key file");
    assert!(after == before, "the stored bytes are unchanged");
    assert!(
        after.as_slice() == first.to_bytes().as_slice(),
        "the first key is still the stored key"
    );
}

/// Loading from an absent folder reads as absent, and the load creates nothing.
#[test]
fn file_store_load_of_absent_folder_returns_none_and_creates_nothing() {
    let scratch = ScratchDir::new("file-store-absent");
    let folder = scratch.path().join("identity");
    let store = FileEstateIdentityKeyStore::new(folder.clone());

    assert!(
        matches!(store.load_private_key(Uuid::new_v4()), Ok(None)),
        "an absent folder reads as no key"
    );
    assert!(!folder.exists(), "load never creates the folder");
}

/// A key file that is a symlink is refused on load (O_NOFOLLOW). The link's
/// target is left alone.
#[cfg(unix)]
#[test]
fn file_store_symlinked_key_is_refused() {
    let scratch = ScratchDir::new("file-store-symlink-key");
    let folder = scratch.path().join("identity");
    private_folder(&folder);
    let target = scratch.path().join("elsewhere.bin");
    let seed = SigningKey::generate(&mut UnwrapErr(SysRng)).to_bytes();
    std::fs::write(&target, seed).expect("target file");
    let id = Uuid::new_v4();
    std::os::unix::fs::symlink(&target, key_file(&folder, id)).expect("symlink");

    let store = FileEstateIdentityKeyStore::new(folder.clone());
    assert!(
        matches!(store.load_private_key(id), Err(EstateError::IdentityKeyStore(_))),
        "a symlinked key is refused on load"
    );
    assert!(
        std::fs::read(&target).expect("target").as_slice() == seed.as_slice(),
        "the symlink target is unchanged"
    );
}

/// An identity folder that is a symlink is refused, on store and on load, and
/// nothing is written through the link.
#[cfg(unix)]
#[test]
fn file_store_symlinked_folder_is_refused() {
    let scratch = ScratchDir::new("file-store-symlink-folder");
    let real = scratch.path().join("real");
    private_folder(&real);
    let link = scratch.path().join("link");
    std::os::unix::fs::symlink(&real, &link).expect("symlink");
    let id = Uuid::new_v4();
    let key = SigningKey::generate(&mut UnwrapErr(SysRng));
    let store = FileEstateIdentityKeyStore::new(link.clone());

    assert!(
        matches!(store.store_private_key(&key, id), Err(EstateError::IdentityKeyStore(_))),
        "store refuses a symlinked folder"
    );
    assert!(
        matches!(store.load_private_key(id), Err(EstateError::IdentityKeyStore(_))),
        "load refuses a symlinked folder"
    );
    assert!(
        std::fs::read_dir(&real).expect("real folder").next().is_none(),
        "no key file was written through the link"
    );
}

/// A folder with any group or other permission bit is refused, on store and on load.
#[cfg(unix)]
#[test]
fn file_store_folder_with_group_or_other_bits_is_refused() {
    for mode in [0o750u32, 0o705u32] {
        let scratch = ScratchDir::new("file-store-mode-bits");
        let folder = scratch.path().join("identity");
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode))
            .expect("chmod folder");
        let id = Uuid::new_v4();
        let key = SigningKey::generate(&mut UnwrapErr(SysRng));
        let store = FileEstateIdentityKeyStore::new(folder.clone());

        assert!(
            matches!(store.store_private_key(&key, id), Err(EstateError::IdentityKeyStore(_))),
            "store refuses a folder with mode {mode:o}"
        );
        assert!(
            matches!(store.load_private_key(id), Err(EstateError::IdentityKeyStore(_))),
            "load refuses a folder with mode {mode:o}"
        );
        assert!(
            std::fs::read_dir(&folder).expect("folder").next().is_none(),
            "no key file was written into a folder with mode {mode:o}"
        );
    }
}

/// A directory named `<uuid>.key` is a non-regular entry: load and delete refuse it,
/// and store does not replace it.
#[test]
fn file_store_non_regular_entry_is_refused() {
    let scratch = ScratchDir::new("file-store-non-regular");
    let folder = scratch.path().join("identity");
    private_folder(&folder);
    let id = Uuid::new_v4();
    std::fs::create_dir(key_file(&folder, id)).expect("directory named like a key");
    let key = SigningKey::generate(&mut UnwrapErr(SysRng));
    let store = FileEstateIdentityKeyStore::new(folder.clone());

    assert!(
        matches!(store.load_private_key(id), Err(EstateError::IdentityKeyStore(_))),
        "load refuses a non-regular entry"
    );
    assert!(
        matches!(store.delete_private_key(id), Err(EstateError::IdentityKeyStore(_))),
        "delete refuses a non-regular entry"
    );
    assert!(
        store.store_private_key(&key, id).is_err(),
        "store does not replace a non-regular entry"
    );
    assert!(
        key_file(&folder, id).is_dir(),
        "the directory entry is left in place"
    );
}

/// A key file whose length is not 32 bytes is refused on load.
#[test]
fn file_store_wrong_length_is_refused() {
    for len in [0usize, 31, 33] {
        let scratch = ScratchDir::new("file-store-length");
        let folder = scratch.path().join("identity");
        private_folder(&folder);
        let id = Uuid::new_v4();
        std::fs::write(key_file(&folder, id), vec![7u8; len]).expect("short key file");

        assert!(
            matches!(
                FileEstateIdentityKeyStore::new(folder.clone()).load_private_key(id),
                Err(EstateError::IdentityKeyStore(_))
            ),
            "a {len}-byte key file is refused"
        );
    }
}

/// Delete removes the key, and a second delete of the same key is also Ok.
#[test]
fn file_store_delete_is_idempotent() {
    let scratch = ScratchDir::new("file-store-delete");
    let folder = scratch.path().join("identity");
    let id = Uuid::new_v4();
    let store = FileEstateIdentityKeyStore::new(folder.clone());
    store
        .store_private_key(&SigningKey::generate(&mut UnwrapErr(SysRng)), id)
        .expect("store");

    store.delete_private_key(id).expect("first delete");
    store.delete_private_key(id).expect("second delete is Ok");
    assert!(
        matches!(store.load_private_key(id), Ok(None)),
        "the key is gone after delete"
    );
    assert!(!key_file(&folder, id).exists(), "no key file remains");
}
