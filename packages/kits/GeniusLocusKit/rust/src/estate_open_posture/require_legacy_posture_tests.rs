// codechi:test zut
// Tests of require_legacy_posture over a legacy database and the key beside it.

use std::path::Path;

use persistence_kit::INSTALL_KEY_FILE;

use crate::estate_catalog::{EstateCatalogNames, EstateManifestEncryption};
use super::EstateOpenPosture;
use super::EstatePostureMismatch;
use super::test_support::scratch;

/// The names in `directory`, sorted.
fn listing(directory: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(directory).unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

#[test]
fn require_legacy_posture_checks_the_file_and_the_key_beside_it() {
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};
    use EstatePostureMismatch::{
        EncryptedRequestedOnPlaintextFile, KeyHeldForAbsentLegacyDatabase, PlaintextRequestedOnNonPlaintextFile,
    };

    let plaintext: &[u8] = b"SQLite format 3\0 and a body";
    let ciphertext: &[u8] = &[0xA7; 4096];
    let empty: &[u8] = b"";
    let mut failures = Vec::new();
    for (name, contents, key, requested, expected) in [
        ("absent, key held, encrypted", None, true, Encrypted, Err(KeyHeldForAbsentLegacyDatabase)),
        ("empty, key held, plaintext", Some(empty), true, Plaintext, Err(KeyHeldForAbsentLegacyDatabase)),
        ("absent, key held, off", None, true, Off, Err(KeyHeldForAbsentLegacyDatabase)),
        ("absent, no key, encrypted", None, false, Encrypted, Ok(())),
        ("empty, no key, plaintext", Some(empty), false, Plaintext, Ok(())),
        ("plaintext, key held, encrypted", Some(plaintext), true, Encrypted, Ok(())),
        ("plaintext, no key, encrypted", Some(plaintext), false, Encrypted, Err(EncryptedRequestedOnPlaintextFile)),
        ("ciphertext, no key, plaintext", Some(ciphertext), false, Plaintext, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("ciphertext, key held, encrypted", Some(ciphertext), true, Encrypted, Ok(())),
        ("ciphertext, no key, off", Some(ciphertext), false, Off, Ok(())),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let database = dir.join(EstateCatalogNames::DATABASE);
            if let Some(contents) = contents {
                std::fs::write(&database, contents).unwrap();
            }
            if key {
                std::fs::write(dir.join(INSTALL_KEY_FILE), [42u8; 32]).unwrap();
            }
            let before = listing(&dir);

            let actual = EstateOpenPosture::require_legacy_posture(&database, requested);

            assert_eq!(actual, expected, "{name}");
            if actual == Err(KeyHeldForAbsentLegacyDatabase) {
                assert_eq!(actual.unwrap_err().to_string(), "the legacy estate's database file is absent or empty, but a key is held for it. The legacy estate is left where it is and no new key is minted: restore the legacy database file before the estate is opened.", "{name}");
            }
            assert_eq!(listing(&dir), before, "{name}: directory listing");
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
