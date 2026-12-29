use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::EstateFormatVersion;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

/// A mount opens a current estate and keeps its stamp, and it creates an absent
/// estate at the current format with the default span encoder provisioned. With no
/// install key beside the absent path, the new estate is plaintext (the S-206 control).
#[test]
fn mount_opens_a_current_estate_and_creates_an_absent_one_with_the_default_encoder() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-positive");
    setup(&scratch);
    let current = record_in(&scratch, "current");
    let current_path = path_text(&current);
    std::fs::create_dir_all(&current.directory).expect("the estate directory is created");
    current_estate(&current_path);
    assert_eq!(
        stamp_of(&current_path),
        Some(EstateFormatVersion::CURRENT),
        "precondition: the fixture is stamped at the current format"
    );

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&registry, &current);
    close_mount(&registry, &mount);
    assert_eq!(stamp_of(&current_path), Some(EstateFormatVersion::CURRENT));

    let absent = record_in(&scratch, "absent");
    let absent_path = path_text(&absent);
    assert!(!absent.directory.exists(), "precondition: the estate directory is absent");
    let mount = expect_mount(&registry, &absent);
    let provider = provisioned_provider(&mount);
    close_mount(&registry, &mount);
    assert!(absent.database_path().exists(), "the mount creates the estate file");
    assert_eq!(stamp_of(&absent_path), Some(EstateFormatVersion::CURRENT));
    assert_eq!(
        provider.as_deref(),
        Some(DEFAULT_ENCODER),
        "a mount of an absent file provisions the default encoder"
    );
    assert_plaintext_file(&absent_path);
    assert!(
        !key_beside(&absent.directory),
        "a plaintext mount of an absent estate with no install key creates no db.key"
    );
    assert!(!absent.manifest_path().exists());
}

/// A serve open admits a current estate and keeps its stamp, and it creates an
/// absent estate at the current format with the default span encoder provisioned.
// slow: end-to-end product validation (live estate) (9.853 s solo).
#[test]
fn serve_open_opens_a_current_estate_and_creates_an_absent_one_with_the_default_encoder() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-positive");
    setup(&scratch);
    let current = record_in(&scratch, "current");
    let current_path = path_text(&current);
    std::fs::create_dir_all(&current.directory).expect("the estate directory is created");
    current_estate(&current_path);
    assert_eq!(
        stamp_of(&current_path),
        Some(EstateFormatVersion::CURRENT),
        "precondition: the fixture is stamped at the current format"
    );

    let registry = expect_serve_open(&current_path);
    drop(registry);
    assert_eq!(stamp_of(&current_path), Some(EstateFormatVersion::CURRENT));

    let absent = record_in(&scratch, "absent");
    let absent_path = path_text(&absent);
    std::fs::create_dir_all(&absent.directory).expect("the estate directory is created");
    assert!(!absent.database_path().exists(), "precondition: the estate file is absent");
    let registry = expect_serve_open(&absent_path);
    let provider = provisioned_provider(&registry.default);
    drop(registry);
    assert!(absent.database_path().exists(), "the serve open creates the estate file");
    assert_eq!(stamp_of(&absent_path), Some(EstateFormatVersion::CURRENT));
    assert_eq!(
        provider.as_deref(),
        Some(DEFAULT_ENCODER),
        "a serve open of an absent file provisions the default encoder"
    );
}

#[test]
fn maintenance_open_refuses_an_older_estate_stamp_and_leaves_it() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("maintenance-older");
    setup(&scratch);
    let record = record_in(&scratch, "older");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    estate_at(&path, EstateFormatVersion::V1_17);
    assert_eq!(
        stamp_of(&path),
        Some(EstateFormatVersion::V1_17),
        "precondition: the fixture is stamped 1.17"
    );

    let refusal = match EstateRegistry::new_sqlite_for_maintenance_with_report_at(&path, OWNER, OPEN_MILLIS) {
        Ok(_opened) => panic!("the maintenance open of an older stamp must be refused, but it opened"),
        Err(message) => message,
    };
    assert!(refusal.contains("requires migration to"), "unexpected refusal: {refusal}");
    assert_eq!(
        stamp_of(&path),
        Some(EstateFormatVersion::V1_17),
        "the refused maintenance open leaves the stamp at 1.17"
    );
}
