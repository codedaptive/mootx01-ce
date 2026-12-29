use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::{EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit::EstateRecord;
use genius_locus_kit_migrations::MigrationChainError;
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

/// After the caller releases all estate handles, checks the current stamp through
/// the adopted key, the nonplaintext header, unchanged key bytes and no remaining WAL.
fn assert_encrypted_estate_still_current(record: &EstateRecord, key_before: &[u8]) {
    let path = path_text(record);
    assert_eq!(
        stamp_of(&path),
        Some(EstateFormatVersion::CURRENT),
        "an open of a current encrypted estate keeps its stamp, read back through the adopted key"
    );
    assert_encrypted_file(&path);
    assert_eq!(
        std::fs::read(record.directory.join(persistence_kit::INSTALL_KEY_FILE)).expect("db.key reads"),
        key_before,
        "an open never rewrites the key beside the estate"
    );
    assert_no_wal(&record.directory);
}

fn assert_encrypted_estate_refused(
    scratch: &ScratchDir,
    name: &str,
    version: EstateFormatVersion,
    error: impl Fn() -> MigrationChainError,
) {
    let record = record_in(scratch, name);
    let path = path_text(&record);
    encrypted_estate_at(&record, version);
    let before = snapshot(&record.directory);
    assert!(
        before.contains_key(persistence_kit::INSTALL_KEY_FILE),
        "precondition: the key file is part of the compared directory"
    );
    let expected = refusal(&path, error());

    let registry = EstateRegistry::new_inmemory_bare();
    let mounted = expect_mount_request_refusal(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))),
    );
    assert_eq!(mounted, expected, "the mount refuses the encrypted estate with the chain's refusal");
    assert_untouched(&record.directory, &before);

    let served = expect_serve_refusal(&path);
    assert_eq!(served, expected, "the serve open refuses the encrypted estate with the chain's refusal");
    assert_untouched(&record.directory, &before);
}

#[test]
fn encrypted_estate_at_the_current_stamp_opens_through_mount_and_serve_open() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("encrypted-current");
    setup(&scratch);
    let record = record_in(&scratch, "current");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let key_before = std::fs::read(record.directory.join(persistence_kit::INSTALL_KEY_FILE)).expect("db.key reads");

    // Scopes release every store and coordinator before the next entry opens the
    // same fixture. Provider probes check metadata readability, not encoder choice.
    {
        let registry = EstateRegistry::new_inmemory_bare();
        let mount = expect_mount_request(
            &registry,
            &record,
            mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))),
        );
        let _provider = provisioned_provider(&mount);
        close_mount(&registry, &mount);
    }
    assert_encrypted_estate_still_current(&record, &key_before);
    assert!(!record.manifest_path().exists(), "a mount of an existing estate writes no estate.json");

    {
        let registry = expect_serve_open(&path);
        let _provider = provisioned_provider(&registry.default);
    }
    assert_encrypted_estate_still_current(&record, &key_before);
}

#[test]
fn encrypted_estate_with_an_older_stamp_is_refused_and_leaves_the_file_and_key_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("encrypted-older");
    setup(&scratch);
    assert_encrypted_estate_refused(&scratch, "older", EstateFormatVersion::V1_17, || {
        MigrationChainError::MigrationRequired {
            cause: MigrationRequiredCause::FormatStamp {
                stored: EstateFormatVersion::V1_17,
                required: EstateFormatVersion::CURRENT,
            },
        }
    });
}

#[test]
fn encrypted_estate_with_a_future_stamp_is_refused_and_leaves_the_file_and_key_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("encrypted-future");
    setup(&scratch);
    assert_encrypted_estate_refused(&scratch, "future", FUTURE, || MigrationChainError::UnsupportedFuture {
        found: FUTURE,
        current: EstateFormatVersion::CURRENT,
    });
}
