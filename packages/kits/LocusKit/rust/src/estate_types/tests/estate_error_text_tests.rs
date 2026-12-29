// codechi:test zit
use super::super::{EstateError, IdentityKeyUnavailableReason};
use persistence_kit::StorageError;

#[test]
fn estate_error_text_matches_swift() {
    let estate_id = uuid::Uuid::parse_str("3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b").unwrap();
    let cases = [
        ("substrate", EstateError::SubstrateUnavailable("disk full".into()),
         "SubstrateUnavailable: disk full"),
        ("substrate quotes", EstateError::SubstrateUnavailable("say \"hi\"".into()),
         "SubstrateUnavailable: say \"hi\""),
        ("storage", EstateError::Storage(StorageError::BackendUnavailable { reason: "disk gone".into() }),
         "backend unavailable: disk gone"),
        ("manifest mismatch", EstateError::ManifestMismatch {
            key: "bitmap_layout_version".into(), found: "2".into(), expected: "1".into(),
        }, "ManifestMismatch: key='bitmap_layout_version' found='2' expected='1'"),
        ("empty owner", EstateError::EmptyOwnerIdentifier, "EmptyOwnerIdentifier"),
        ("key exists", EstateError::IdentityKeyExists { estate_id },
         "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b already has a stored identity key"),
        ("not federating", EstateError::IdentityKeyUnavailable {
            estate_id, reason: IdentityKeyUnavailableReason::NotFederating,
        }, "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b was opened without federation; it has no signing identity"),
        ("absent", EstateError::IdentityKeyUnavailable {
            estate_id, reason: IdentityKeyUnavailableReason::Absent,
        }, "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b has no identity key in its key store"),
        ("key mismatch", EstateError::IdentityKeyUnavailable {
            estate_id, reason: IdentityKeyUnavailableReason::Mismatch {
                manifest_public_key: "AAAA".into(), stored_public_key: "BBBB".into(),
            },
        }, "estate 3f2a1b4c-5d6e-4f70-8a9b-0c1d2e3f4a5b identity key does not match the manifest ed25519_public_key (manifest AAAA, stored BBBB)"),
        // Swift uses a separate Keychain error instead of this store diagnostic.
        ("identity key store", EstateError::IdentityKeyStore("boom".into()), "boom"),
        // Swift uses Keychain and does not require an identity folder.
        ("identity folder required", EstateError::IdentityFolderRequired,
         "federating open of a durable estate requires an identity folder"),
    ];
    for (name, err, expected) in cases {
        assert_eq!(err.to_string(), expected, "{name}");
    }
}
