use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::{EstateFormatVersion, MigrationRequiredCause};
use genius_locus_kit_migrations::MigrationChainError;

use crate::scratch::ScratchDir;

use super::add_page_reserve::add_page_reserve;
use super::support::*;
use super::support_opens::*;

const RESERVE_BYTES: i32 = 12;

fn reserve12_estate_at(path: &str, version: EstateFormatVersion) {
    estate_at(path, version);
    add_page_reserve(path, RESERVE_BYTES);
    assert_eq!(std::fs::read(path).expect("the reserve fixture reads")[20] as i32, RESERVE_BYTES);
}

#[test]
fn mount_refuses_an_older_stamp_before_geometry_normalization_touches_the_file() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-reserve");
    setup(&scratch);
    let record = record_in(&scratch, "reserve");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    reserve12_estate_at(&path, EstateFormatVersion::V1_17);
    let header = std::fs::read(&path).expect("the fixture reads");
    assert_eq!(
        header[20] as i32, RESERVE_BYTES,
        "precondition: header byte 20 records the per-page reserve"
    );
    assert!(
        !record.directory.join(persistence_kit::INSTALL_KEY_FILE).exists(),
        "precondition: no db.key sits beside the estate"
    );
    assert_eq!(
        stamp_of(&path),
        Some(EstateFormatVersion::V1_17),
        "precondition: the fixture is stamped 1.17"
    );
    let before = snapshot(&record.directory);

    let registry = EstateRegistry::new_inmemory_bare();
    let error = expect_mount_refusal(&registry, &record);
    assert_untouched(&record.directory, &before);
    assert_eq!(
        error,
        refusal(
            &path,
            MigrationChainError::MigrationRequired {
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_17,
                    required: EstateFormatVersion::CURRENT,
                }
            }
        )
    );
}

/// A complete estate stamped 1.17 and a complete estate stamped one minor version
/// above the current format are each refused by a mount, and each file is left as it
/// was. Both mounts are attempted on one in-memory registry, each against its own
/// directory under the scratch root.
#[test]
fn mount_refuses_older_and_future_stamps_and_leaves_the_files_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-older-future");
    setup(&scratch);

    let older = record_in(&scratch, "older");
    let older_path = path_text(&older);
    std::fs::create_dir_all(&older.directory).expect("the estate directory is created");
    estate_at(&older_path, EstateFormatVersion::V1_17);
    assert_eq!(
        stamp_of(&older_path),
        Some(EstateFormatVersion::V1_17),
        "precondition: the older fixture is stamped 1.17"
    );
    let before = snapshot(&older.directory);
    let registry = EstateRegistry::new_inmemory_bare();
    let error = expect_mount_refusal(&registry, &older);
    assert_eq!(
        error,
        refusal(
            &older_path,
            MigrationChainError::MigrationRequired {
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_17,
                    required: EstateFormatVersion::CURRENT,
                }
            }
        )
    );
    assert_untouched(&older.directory, &before);

    let future = record_in(&scratch, "future");
    let future_path = path_text(&future);
    std::fs::create_dir_all(&future.directory).expect("the estate directory is created");
    estate_at(&future_path, FUTURE);
    assert_eq!(
        stamp_of(&future_path),
        Some(FUTURE),
        "precondition: the future fixture is stamped one minor above the current format"
    );
    let before = snapshot(&future.directory);
    let error = expect_mount_refusal(&registry, &future);
    assert_eq!(
        error,
        refusal(
            &future_path,
            MigrationChainError::UnsupportedFuture {
                found: FUTURE,
                current: EstateFormatVersion::CURRENT,
            }
        )
    );
    assert_untouched(&future.directory, &before);
}

/// The serve open refuses a complete estate stamped 1.17 and one stamped one minor
/// version above the current format. Each refusal names the chain's error, and each
/// file is left as it was. Both estates are opened in this one test process, each
/// in its own directory.
#[test]
fn serve_open_refuses_older_and_future_stamps_and_leaves_the_files_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-older-future");
    setup(&scratch);

    let older = record_in(&scratch, "older");
    let older_path = path_text(&older);
    std::fs::create_dir_all(&older.directory).expect("the estate directory is created");
    estate_at(&older_path, EstateFormatVersion::V1_17);
    assert_eq!(
        stamp_of(&older_path),
        Some(EstateFormatVersion::V1_17),
        "precondition: the older fixture is stamped 1.17"
    );
    let before = snapshot(&older.directory);
    let error = expect_serve_refusal(&older_path);
    assert_eq!(
        error,
        refusal(
            &older_path,
            MigrationChainError::MigrationRequired {
                cause: MigrationRequiredCause::FormatStamp {
                    stored: EstateFormatVersion::V1_17,
                    required: EstateFormatVersion::CURRENT,
                }
            }
        )
    );
    assert_untouched(&older.directory, &before);

    let future = record_in(&scratch, "future");
    let future_path = path_text(&future);
    std::fs::create_dir_all(&future.directory).expect("the estate directory is created");
    estate_at(&future_path, FUTURE);
    assert_eq!(
        stamp_of(&future_path),
        Some(FUTURE),
        "precondition: the future fixture is stamped one minor above the current format"
    );
    let before = snapshot(&future.directory);
    let error = expect_serve_refusal(&future_path);
    assert_eq!(
        error,
        refusal(
            &future_path,
            MigrationChainError::UnsupportedFuture {
                found: FUTURE,
                current: EstateFormatVersion::CURRENT,
            }
        )
    );
    assert_untouched(&future.directory, &before);
}
