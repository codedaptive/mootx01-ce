//! estate-encryption — the plaintext-to-encrypted estate conversion.
//!
//! Standalone library. The product installer (`mootx01 upgrade`) imports the Swift
//! port, and Rust crates such as PersistenceKit and VaultKit depend on this crate.
//!
//!   EVERY FAILURE PATH LEAVES A WORKING ESTATE AT THE CANONICAL PATH.
//!
//! That invariant is the reason every function in this crate is shaped as it is.
//!
//! The clone is PHYSICAL, via SQLCipher's `sqlcipher_export()` over an
//! ATTACHed encrypted database — never a logical re-import through the
//! capture seam, which would mint new row ids and lose trace rows,
//! fingerprints, and the Merkle rollup.
//!
//! PLATFORM. The Trash seam differs by value rather than by shape:
//! `default_trash` retains the original beside the estate (no cross-platform
//! Trash is bound on the Rust targets), and `SwapOutcome` records where the
//! original and each sidelined `-wal`/`-shm` sibling ended up, so no caller has
//! to infer it from the target. The install key
//! backup (ruling R-12, K-5) is the user's registry on Windows
//! (`InstallKeyBackup::Registry`) and an owner-only dot-folder in the user's
//! home elsewhere; see "Install key custody" below.

// lib.rs is over 150 lines because it is the crate's module index (mod lines and re-exports) plus the two items scripts pin here (sqlite_open_v2, open_flags).

// Links the vendored SQLCipher engine and its OpenSSL libcrypto. Nothing in this
// crate calls the `sqlcipher` crate, and rustc does not link a dependency that no
// code names, so without this line both would be left off the link: the
// `-lsqlcipher` request from libsqlite3-sys would fail or find a system library,
// and the codec's ERR_* and EVP_* symbols would be undefined.
extern crate sqlcipher;

use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

use rusqlite::Connection;

// ─────────────────────────────────────────────────────────────────────────────
// Errors
// ─────────────────────────────────────────────────────────────────────────────

mod migration_error;
pub use migration_error::MigrationError;

mod migration_result;
pub use migration_result::MigrationResult;

// ─────────────────────────────────────────────────────────────────────────────
// SQLite initialization and connection opens
// ─────────────────────────────────────────────────────────────────────────────

mod sqlite_initialize_result;
use sqlite_initialize_result::sqlite_initialize_result;
#[cfg(test)]
use sqlite_initialize_result::SQLITE_INITIALIZE_RESULT;

// sqlite_open_v2 stays in lib.rs: scripts/check-sqlite-opens.py pins the crate's one raw open to this file.
/// Opens a connection only when the recorded SQLite initialization succeeded.
/// Reads that result before consulting the test-only override on every call. A failed
/// initialization returns `SqliteInitializeFailed` without opening anything. Every successful
/// open disables double-quoted string literals in DML and DDL before returning. Open and
/// configuration failures stay inner rusqlite errors; configuration failure drops the new
/// connection rather than returning a usable handle.
///
/// The initialization override is available only with the test-only feature:
#[cfg_attr(feature = "test-init-seam", doc = "```")]
#[cfg_attr(feature = "test-init-seam", doc = "use std::sync::Arc;")]
#[cfg_attr(feature = "test-init-seam", doc = "use estate_encryption::{sqlite_open_v2, with_sqlite_initialize_override, MigrationError, SqliteInitializeOverride};")]
#[cfg_attr(feature = "test-init-seam", doc = "let seam = Arc::new(SqliteInitializeOverride::new(|| 1));")]
#[cfg_attr(feature = "test-init-seam", doc = "let result = with_sqlite_initialize_override(seam, || sqlite_open_v2(\":memory:\", rusqlite::OpenFlags::default()));")]
#[cfg_attr(feature = "test-init-seam", doc = "assert!(matches!(result, Err(MigrationError::SqliteInitializeFailed { rc: 1 })));")]
#[cfg_attr(not(feature = "test-init-seam"), doc = "```compile_fail,E0432")]
#[cfg_attr(not(feature = "test-init-seam"), doc = "use estate_encryption::{SqliteInitializeOverride, with_sqlite_initialize_override};")]
/// ```
pub fn sqlite_open_v2<P: AsRef<Path>>(
    path: P,
    flags: rusqlite::OpenFlags,
) -> MigrationResult<rusqlite::Result<Connection>> {
    let recorded = sqlite_initialize_result();
    #[cfg(any(test, feature = "test-init-seam"))]
    let recorded = SQLITE_INITIALIZE_OVERRIDE
        .with(|cell| cell.borrow().as_ref().map_or(recorded, |seam| seam.result()));
    if recorded != rusqlite::ffi::SQLITE_OK {
        return Err(MigrationError::SqliteInitializeFailed { rc: recorded });
    }
    Ok(Connection::open_with_flags(path, flags)
        .map_err(primary_open_error)
        .and_then(|connection| {
            configure_sqlite_dqs(&connection)?;
            Ok(connection)
        }))
}

mod primary_open_error;
use primary_open_error::primary_open_error;

mod configure_sqlite_dqs;
use configure_sqlite_dqs::configure_sqlite_dqs;
#[cfg(test)]
use configure_sqlite_dqs::SQLITE_DQS_CONFIG_OVERRIDE;

// S-84 rejects the test-only feature whenever debug assertions are off (the release
// profile default), not based on whether the selected profile is named release.
#[cfg(all(feature = "test-init-seam", not(debug_assertions)))]
compile_error!("test-init-seam is test-only and must only be enabled from [dev-dependencies] (S-84); builds without debug assertions are forbidden");
#[cfg(all(feature = "test-seams", not(debug_assertions)))]
compile_error!("test-seams is test-only and must only be enabled by the crate's own test build (S-84); builds without debug assertions are forbidden");

#[cfg(any(test, feature = "test-init-seam"))]
mod sqlite_initialize_override;
#[cfg(any(test, feature = "test-init-seam"))]
pub use sqlite_initialize_override::SqliteInitializeOverride;
#[cfg(any(test, feature = "test-init-seam"))]
use sqlite_initialize_override::SQLITE_INITIALIZE_OVERRIDE;

#[cfg(any(test, feature = "test-init-seam"))]
mod with_sqlite_initialize_override;
#[cfg(any(test, feature = "test-init-seam"))]
pub use with_sqlite_initialize_override::with_sqlite_initialize_override;

// ─────────────────────────────────────────────────────────────────────────────
// The linked engine
// ─────────────────────────────────────────────────────────────────────────────

mod sqlite_version_floor;
pub use sqlite_version_floor::SQLITE_VERSION_FLOOR;

mod check_sqlite_version;
use check_sqlite_version::dotted_version;
use check_sqlite_version::check_sqlite_version;

mod check_cipher_linked;
use check_cipher_linked::check_cipher_linked;

mod live_cipher_version;
use live_cipher_version::live_cipher_version;

mod check_linked_engine;
use check_linked_engine::check_linked_engine;

#[cfg(test)]
mod linked_engine;
#[cfg(test)]
use linked_engine::LinkedEngine;
#[cfg(test)]
use linked_engine::LINKED_ENGINE_OVERRIDE;

#[cfg(test)]
mod with_linked_engine_override;
#[cfg(test)]
use with_linked_engine_override::with_linked_engine_override;

#[cfg(test)]
mod with_cipher_status_override;
#[cfg(test)]
use with_cipher_status_override::CIPHER_STATUS_OVERRIDE;
#[cfg(test)]
use with_cipher_status_override::with_cipher_status_override;

mod escaped_for_display;
pub use escaped_for_display::escaped_for_display;
pub use escaped_for_display::is_escaped_scalar;

mod quoted_for_display;
pub use quoted_for_display::quoted_for_display;

mod sqlite_error;
use sqlite_error::sqlite_error;
use sqlite_error::sqlite_error_escaped_detail;
use sqlite_error::sqlite_message;

// ─────────────────────────────────────────────────────────────────────────────
// Detection
// ─────────────────────────────────────────────────────────────────────────────

mod estate_file_state;
pub use estate_file_state::EstateFileState;

mod plaintext_sqlite_magic;
pub use plaintext_sqlite_magic::PLAINTEXT_SQLITE_MAGIC;

mod detect_estate_file_state;
pub use detect_estate_file_state::detect_estate_file_state;

mod check_pre_encryption_orphan;
pub use check_pre_encryption_orphan::check_pre_encryption_orphan;

mod pre_encryption_aside;
pub use pre_encryption_aside::pre_encryption_aside;
mod pre_encryption_aside_files;
pub use pre_encryption_aside_files::pre_encryption_aside_files;
mod pre_encryption_aside_files_type;
pub use pre_encryption_aside_files_type::PreEncryptionAsideFiles;

mod is_empty_regular_file;
use is_empty_regular_file::is_empty_regular_file;

mod siblings_hold_nothing;
use siblings_hold_nothing::siblings_hold_nothing;

// ─────────────────────────────────────────────────────────────────────────────
// Raw-connection helpers
// ─────────────────────────────────────────────────────────────────────────────

mod key_hex;
pub use key_hex::key_hex;

mod sql_quoted;
pub use sql_quoted::sql_quoted;

mod sql_identifier_quoted;
pub use sql_identifier_quoted::sql_identifier_quoted;

mod raw_key_literal;
use raw_key_literal::raw_key_literal;

mod check_cipher_status;
use check_cipher_status::check_cipher_status;

mod require_cipher_active;
pub use require_cipher_active::require_cipher_active;

mod open_raw;
pub use open_raw::open_raw;

mod exec;
pub use exec::exec;

mod remove_database;
pub use remove_database::remove_database;

mod sibling;
use sibling::sibling;

mod encrypting_path_directory;
use encrypting_path_directory::encrypting_path_directory;

mod resolved_path;
use resolved_path::resolved_path;

mod is_source_file;
use is_source_file::is_source_file;

mod is_present;
use is_present::is_present;

mod was_absent;
use was_absent::was_absent;

mod created_destination;
use created_destination::CreatedDestination;
use created_destination::created_file_is_source_family;

mod create_destination;
use create_destination::create_destination;

mod remove_created_destination;
use remove_created_destination::remove_created_destination;

// ─────────────────────────────────────────────────────────────────────────────
// The clone
// ─────────────────────────────────────────────────────────────────────────────

mod export_encrypted_copy;
pub use export_encrypted_copy::export_encrypted_copy;

mod restore_source_rowids;
use restore_source_rowids::restore_source_rowids;

mod keyless_plain_tables;
use keyless_plain_tables::keyless_plain_tables;

mod free_rowid_alias;
use free_rowid_alias::free_rowid_alias;

mod visible_columns;
use visible_columns::visible_columns;

mod rewrite_with_rowids;
use rewrite_with_rowids::rewrite_with_rowids;

mod rewritten_rows_match;
use rewritten_rows_match::rewritten_rows_match;

mod query_names;
use query_names::query_names;

mod count_for_table;
use count_for_table::count_for_table;

mod rowid_step_error;
use rowid_step_error::rowid_step_error;

// ─────────────────────────────────────────────────────────────────────────────
// Verification
// ─────────────────────────────────────────────────────────────────────────────

mod verification_counts_type;
pub use verification_counts_type::VerificationCounts;

mod count_rows;
pub use count_rows::count_rows;

mod verification_counts;
pub use verification_counts::verification_counts;

mod schema_objects;
pub use schema_objects::schema_objects;

mod all_table_counts;
pub use all_table_counts::all_table_counts;

mod assert_integrity;
#[cfg(test)]
use assert_integrity::integrity_findings_description;
pub use assert_integrity::assert_integrity;

mod table_counts_description;
pub use table_counts_description::table_counts_description;

mod verify_encrypted_copy;
pub use verify_encrypted_copy::verify_encrypted_copy;

// ─────────────────────────────────────────────────────────────────────────────
// Swap seams
// ─────────────────────────────────────────────────────────────────────────────

mod daemon_control;
pub use daemon_control::DaemonControl;

mod trash_item;
pub use trash_item::TrashItem;

mod retain_original;
pub use retain_original::retain_original;

mod default_trash;
pub use default_trash::default_trash;

mod sibling_outcome;
pub use sibling_outcome::SiblingOutcome;

mod swap_files;
pub use swap_files::SwapFiles;

mod swap_outcome;
pub use swap_outcome::SwapOutcome;

// ─────────────────────────────────────────────────────────────────────────────
// The swap (file work only)
// ─────────────────────────────────────────────────────────────────────────────

mod swap_files_in_place;
use swap_files_in_place::swap_files_in_place;

mod swap_ops;
use swap_ops::SwapOps;

mod std_swap_ops;
use std_swap_ops::StdSwapOps;

mod swap_files_in_place_with;
use swap_files_in_place_with::swap_files_in_place_with;

mod unwind_report;
use unwind_report::UnwindReport;

mod unwind_swap;
use unwind_swap::unwind_swap;

mod remove_if_present;
use remove_if_present::remove_if_present;

mod swap_failed;
use swap_failed::swap_failed;

mod swap_in_encrypted_copy_reporting;
pub use swap_in_encrypted_copy_reporting::swap_in_encrypted_copy_reporting;

mod classify_seam_answer;
use classify_seam_answer::classify_seam_answer;

// ─────────────────────────────────────────────────────────────────────────────
// The full migration
// ─────────────────────────────────────────────────────────────────────────────

mod migrate;
pub use migrate::migrate;

#[cfg(test)]
mod announce_skip;
#[cfg(test)]
use announce_skip::announce_skip;

#[cfg(all(test, unix))]
mod running_as_root;
#[cfg(all(test, unix))]
use running_as_root::running_as_root;

#[cfg(all(test, unix))]
mod skip_if_root;
#[cfg(all(test, unix))]
use skip_if_root::skip_if_root;

/// Lets tests/test_support/mod.rs name crate items as `estate_encryption::…` in the
/// lib's test build, as the integration program names them.
#[cfg(test)]
extern crate self as estate_encryption;

/// The test helpers shared with the integration program (tests/integration/main.rs).
#[cfg(test)]
#[path = "../tests/test_support/mod.rs"]
pub(crate) mod test_support;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod open_raw_key_tests;

#[cfg(test)]
mod raw_key_literal_tests;

#[cfg(test)]
mod export_key_tests;

#[cfg(test)]
mod export_destination_tests;

#[cfg(test)]
mod export_rowid_tests;

#[cfg(test)]
mod pre_encryption_orphan_tests;

#[cfg(test)]
mod encrypting_dir_guard_tests;

#[cfg(test)]
mod sqlite_floor_tests;

#[cfg(test)]
mod sqlite_init_once_tests;

#[cfg(test)]
mod primary_open_error_tests;

#[cfg(test)]
mod install_key_tests;

#[cfg(test)]
mod swap_seam_tests;

#[cfg(test)]
mod cipher_status_tests;

#[cfg(test)]
mod owner_only_sddl_tests;

// The seams below are crate-private; the test-only `test-seams` feature makes
// them public at the crate root for the integration tests in tests/integration/.
mod create_key_file_seamed;
#[cfg(feature = "test-seams")]
pub use create_key_file_seamed::create_key_file_seamed;
#[cfg(not(feature = "test-seams"))]
use create_key_file_seamed::create_key_file_seamed;

mod owner_only_file;
pub use owner_only_file::create_new_owner_only;
pub use owner_only_file::OwnerOnlyTargetError;
#[cfg(windows)]
pub use owner_only_file::{current_user_key_owned_by_current_user, restrict_current_user_key_to_owner, OwnerOnlyTarget};
#[cfg(feature = "test-seams")]
pub use owner_only_file::create_new_owner_only_with;
#[cfg(feature = "test-seams")]
pub use owner_only_file::pin_owner_only;
#[cfg(not(feature = "test-seams"))]
use owner_only_file::pin_owner_only;
#[cfg(any(windows, test))]
use owner_only_file::owner_only_sddl;

mod repair_install_key_seamed;
#[cfg(feature = "test-seams")]
pub use repair_install_key_seamed::repair_install_key_seamed;
#[cfg(not(feature = "test-seams"))]
use repair_install_key_seamed::repair_install_key_seamed;

mod check_backup_folder_with;
use check_backup_folder_with::backup_folder_access;
#[cfg(feature = "test-seams")]
pub use check_backup_folder_with::check_backup_folder_with;
#[cfg(not(feature = "test-seams"))]
use check_backup_folder_with::check_backup_folder_with;

mod ensure_backup_folder_with;
#[cfg(feature = "test-seams")]
pub use ensure_backup_folder_with::ensure_backup_folder_with;
#[cfg(not(feature = "test-seams"))]
use ensure_backup_folder_with::ensure_backup_folder_with;

mod write_backup_record_seamed;
#[cfg(feature = "test-seams")]
pub use write_backup_record_seamed::write_backup_record_seamed;
#[cfg(not(feature = "test-seams"))]
use write_backup_record_seamed::write_backup_record_seamed;

mod backup_temp_attempts;
#[cfg(feature = "test-seams")]
pub use backup_temp_attempts::BACKUP_TEMP_ATTEMPTS;
#[cfg(not(feature = "test-seams"))]
use backup_temp_attempts::BACKUP_TEMP_ATTEMPTS;

mod close_observed;
#[cfg(feature = "test-seams")]
pub use close_observed::close_observed;
#[cfg(not(feature = "test-seams"))]
use close_observed::close_observed;

mod stage_temp;
#[cfg(feature = "test-seams")]
pub use stage_temp::stage_temp;
#[cfg(not(feature = "test-seams"))]
use stage_temp::stage_temp;

mod stage_temp_with;
#[cfg(feature = "test-seams")]
pub use stage_temp_with::stage_temp_with;
#[cfg(not(feature = "test-seams"))]
use stage_temp_with::stage_temp_with;

mod rename_no_replace;
#[cfg(feature = "test-seams")]
pub use rename_no_replace::rename_no_replace;
#[cfg(not(feature = "test-seams"))]
use rename_no_replace::rename_no_replace;

mod backup_file_error;
#[cfg(feature = "test-seams")]
pub use backup_file_error::BackupFileError;
#[cfg(not(feature = "test-seams"))]
use backup_file_error::BackupFileError;

mod write_backup_record_with;
#[cfg(feature = "test-seams")]
pub use write_backup_record_with::write_backup_record_with;
#[cfg(not(feature = "test-seams"))]
use write_backup_record_with::write_backup_record_with;

mod repair_install_key_with;
#[cfg(feature = "test-seams")]
pub use repair_install_key_with::repair_install_key_with;
#[cfg(not(feature = "test-seams"))]
use repair_install_key_with::repair_install_key_with;

#[cfg(all(feature = "test-seams", unix))]
pub use install_key_phrase::backup_links_unsupported;

// Two seams no production path calls. `write_backup_record_file` is built for the unit
// tests in install_key_tests.rs and for the integration tests; `create_backup_temp_with`
// only for the integration tests, so it exists only with the feature.
#[cfg(any(test, feature = "test-seams"))]
mod write_backup_record_file;
#[cfg(feature = "test-seams")]
pub use write_backup_record_file::write_backup_record_file;
#[cfg(all(test, not(feature = "test-seams")))]
use write_backup_record_file::write_backup_record_file;

#[cfg(feature = "test-seams")]
mod create_backup_temp_with;
#[cfg(feature = "test-seams")]
pub use create_backup_temp_with::create_backup_temp_with;

// The errno values the link-unsupported and rename-unsupported refusals read, for the
// tests that inject them, so no test keeps its own copy of a platform's number. With the
// feature they are public at the crate root; the unit tests built without it reach the
// four link errnos by a private path (the rename-only two are only injected by the
// integration program, which always has the feature). ENOTSUP and EOPNOTSUPP come from
// `link_errno`, which `rename_errno` shares.
#[cfg(all(unix, feature = "test-seams"))]
pub use link_errno::{ENOTSUP, EOPNOTSUPP, EPERM, EXDEV};
#[cfg(all(unix, feature = "test-seams"))]
pub use rename_errno::{EINVAL, ENOSYS};
#[cfg(all(unix, test, not(feature = "test-seams")))]
use link_errno::{ENOTSUP, EOPNOTSUPP, EPERM, EXDEV};

// ─────────────────────────────────────────────────────────────────────────────
// Install key custody — ruling R-12 (rules K-1..K-10)
// ─────────────────────────────────────────────────────────────────────────────
//
// TWO SURFACES, ONE SET OF RULES.
//
// The PRODUCT path is unfenced: `load_install_key` on every open,
// `create_install_key` for the first key only (installer / first encryption),
// `remove_install_key` when an estate is removed (R-33), and
// `repair_install_key` for explicit restoration from its backup (R-79, R-200).
// On Windows, Linux and Rust dev builds on macOS this is the product key
// path. It keeps a `db.key` file beside the databases plus one backup record
// per key directory (K-5): the user's registry on Windows, an owner-only
// dot-folder in the user's home elsewhere.
//
// The Rust port owns install-key custody here: `db.key` plus its backup
// record. Swift product custody is PersistenceKit's `KeychainKeyStore`; the
// Swift file custody in this zone is fenced behind `MOOTX01_HARNESS_KEYFILE`
// (SPEC K-8, H-1, H-2).
//
// The HARNESS pair (`load_or_create_install_key`, `write_install_key`) stays
// behind the `harness-keyfile` feature, see "WHY THE HARNESS PAIR IS FENCED"
// below.
//
// Both surfaces hold the same two invariants, and they are the point of R-12:
//
//   K-1  a key that exists is never regenerated, and
//   K-2  nothing at the key path is deleted, replaced or followed; only an
//        ABSENT path is written, by publishing a staged owner-only temp (0600
//        on unix, an owner-only access list on Windows) with a hard link that
//        fails on any existing entry. There is no fallback: where the
//        key directory cannot hold a hard link the create refuses and writes
//        nothing at the key path. The exceptions are:
//        `remove_install_key` when the estate itself is removed (R-33), and
//        `repair_install_key`, which explicitly replaces a regular file of the
//        wrong length from this directory's matching backup (R-79, R-200).
//
// A different key cannot open an estate encrypted under the old one, so every
// ambiguous state fails loudly; explicit repair only restores backed-up bytes.

mod install_key_byte_count;
pub use install_key_byte_count::INSTALL_KEY_BYTE_COUNT;

mod install_key_file_name;
pub use install_key_file_name::INSTALL_KEY_FILE_NAME;

mod install_key_backup_directory_name;
pub use install_key_backup_directory_name::INSTALL_KEY_BACKUP_DIRECTORY_NAME;

mod install_key_path;
pub use install_key_path::install_key_path;

mod install_key_backup;
pub use install_key_backup::InstallKeyBackup;

#[cfg(not(windows))]
mod platform_default_from_home;
#[cfg(not(windows))]
pub use platform_default_from_home::platform_default_from_home;

#[cfg(not(windows))]
mod platform_default_from_home_in_folder;
#[cfg(not(windows))]
pub use platform_default_from_home_in_folder::platform_default_from_home_in_folder;

mod escape_control_scalars;
pub(crate) use escape_control_scalars::escape_control_scalars;

mod is_plain_backup_name;
pub(crate) use is_plain_backup_name::is_plain_backup_name;

mod check_backup_folder_name;
pub(crate) use check_backup_folder_name::check_backup_folder_name;

mod install_key_backup_product;
pub use install_key_backup_product::InstallKeyBackupProduct;

mod mootx01_install_key_backup_product;
pub(crate) use mootx01_install_key_backup_product::MOOTX01_INSTALL_KEY_BACKUP_PRODUCT;

mod install_key_backup_registry_subkey_for;
pub use install_key_backup_registry_subkey_for::install_key_backup_registry_subkey_for;

mod install_key_source;
pub use install_key_source::InstallKeySource;

mod loaded_install_key;
pub use loaded_install_key::LoadedInstallKey;

mod fnv1a64_hex;
pub use fnv1a64_hex::fnv1a64_hex;

mod standardized_directory;
use standardized_directory::standardized_directory;

#[cfg(test)]
mod install_key_backup_record_name;
#[cfg(test)]
use install_key_backup_record_name::install_key_backup_record_name;

mod key_path_entry;
use key_path_entry::KeyPathEntry;

mod classify_key_path;
use classify_key_path::classify_key_path;

mod path_occupied;
use path_occupied::path_occupied;

mod open_key_create_temp;
use open_key_create_temp::open_key_create_temp;

mod read_no_follow;
use read_no_follow::read_no_follow;

// open_flags stays in lib.rs: scripts/check-linux-build.sh's selftest rewrites lib.rs at the anchor `pub const O_NOFOLLOW` in this module.
/// `open(2)` flag values for `read_no_follow` and `detect_estate_file_state`,
/// declared here because the crate takes no `libc` dependency (the Windows FFI
/// is declared locally the same way). `read_no_follow` takes `O_NOFOLLOW |
/// O_NONBLOCK`. `detect_estate_file_state` follows links and takes
/// `ESTATE_HEADER_OPEN_FLAGS`, which is `O_NONBLOCK | O_NOCTTY` (R-67): the
/// classification open must not make a terminal at the path its controlling
/// terminal. The key-file opens do not take `O_NOCTTY`; R-67 names only the
/// classification open. The values are the platforms' ABI constants and do not
/// change: Darwin `<sys/fcntl.h>`, where `O_NOCTTY` is 0x0002_0000; Linux x86_64
/// takes `O_NOFOLLOW` from `asm-generic/fcntl.h` (0o400000), while arm64
/// overrides it in `arch/arm64/.../asm/fcntl.h` (0o100000; 0o400000 is
/// `O_LARGEFILE` there). `O_NONBLOCK` is 0o4000 on both Linux targets. `O_NOCTTY`
/// is 0o400 on both, since arm64 does not override it. A unix target outside
/// these fails to compile rather than reading through links.
#[cfg(unix)]
mod open_flags {
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub const O_NOFOLLOW: i32 = 0x0100;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub const O_NONBLOCK: i32 = 0x0004;
    /// `O_NOCTTY` on Darwin and iOS (SDK `sys/fcntl.h`), R-67.
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    pub const O_NOCTTY: i32 = 0x0002_0000;

    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pub const O_NOFOLLOW: i32 = 0o400000;
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    pub const O_NOFOLLOW: i32 = 0o100000;
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub const O_NONBLOCK: i32 = 0o4000;
    /// `O_NOCTTY` on Linux x86_64 and arm64 alike (`asm-generic/fcntl.h`; arm64
    /// does not override it), R-67.
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub const O_NOCTTY: i32 = 0o400;

    /// The flags of the classification open in `detect_estate_file_state` (R-67).
    /// `O_CLOEXEC` is not here: std sets it on every open.
    pub const ESTATE_HEADER_OPEN_FLAGS: i32 = O_NONBLOCK | O_NOCTTY;

    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64"))
    )))]
    compile_error!(
        "estate-encryption: declare O_NOFOLLOW, O_NONBLOCK and O_NOCTTY for this unix target"
    );
}

#[cfg(unix)]
mod link_errno;

#[cfg(unix)]
mod rename_errno;

mod create_key_file;
use create_key_file::create_key_file;

mod create_key_file_with;
use create_key_file_with::create_key_file_with;

mod key_link_unsupported;
use key_link_unsupported::key_link_unsupported;

mod getrandom_bytes;
use getrandom_bytes::getrandom_bytes;

// ── The phrase table ────────────────────────────────────────────────────────

mod install_key_phrase;

// ── Backup records ──────────────────────────────────────────────────────────
//
// One record per key directory. Record content: the 32 key bytes, then the
// standardized directory path in UTF-8. The trailing path is what makes an
// FNV collision harmless: a record whose path is not this directory's is never
// taken as a key. A load with a good key file fails on it
// (`InstallKeyUnavailable`, naming the record); with no usable key file the
// load does not restore from it. A removal treats it as no backup for this
// directory and leaves it in place.

mod backup_record;
use backup_record::BackupRecord;

mod backup_record_location;
use backup_record_location::backup_record_location;

mod decode_backup_record;
use decode_backup_record::decode_backup_record;

mod encode_backup_record;
use encode_backup_record::encode_backup_record;

mod check_backup_folder;
use check_backup_folder::check_backup_folder;

mod ensure_backup_folder;
use ensure_backup_folder::ensure_backup_folder;

mod read_backup_record;
use read_backup_record::read_backup_record;

mod backup_record_exists;
use backup_record_exists::backup_record_exists;

mod publish_backup_record;
use publish_backup_record::publish_backup_record;

#[cfg(unix)]
mod link_unsupported;
#[cfg(unix)]
use link_unsupported::link_unsupported;

#[cfg(unix)]
mod rename_unsupported;
#[cfg(unix)]
use rename_unsupported::rename_unsupported;

mod write_backup_record_file_seamed;
use write_backup_record_file_seamed::write_backup_record_file_seamed;

mod create_backup_temp;
use create_backup_temp::create_backup_temp;

mod create_backup_temp_seamed;
use create_backup_temp_seamed::create_backup_temp_seamed;

mod remove_abandoned_file;
use remove_abandoned_file::remove_abandoned_file;

mod sync_folder;
use sync_folder::sync_folder;

mod write_backup_record;
use write_backup_record::write_backup_record;

// ── Product path (unfenced) ─────────────────────────────────────────────────

mod load_install_key;
pub use load_install_key::load_install_key;

mod read_install_key;
pub use read_install_key::read_install_key;

mod install_key_repair;
pub use install_key_repair::InstallKeyRepair;

mod repair_install_key;
pub use repair_install_key::repair_install_key;

mod create_install_key;
pub use create_install_key::create_install_key;

mod remove_install_key;
pub use remove_install_key::remove_install_key;

mod remove_install_key_backup;
pub use remove_install_key_backup::remove_install_key_backup;

mod move_install_key_backup;
pub use move_install_key_backup::move_install_key_backup;

mod first_entry_other_than_key;
use first_entry_other_than_key::first_entry_other_than_key;

mod estate_manifest_limits;
use estate_manifest_limits::{
    ESTATE_DATABASE_SUFFIX, ESTATE_MANIFEST_MAX_BYTES, ESTATE_MANIFEST_MAX_DEPTH, ESTATE_MANIFEST_NAME,
    UTF8_BYTE_ORDER_MARK,
};

mod scan_directory;
use scan_directory::scan_directory;

mod encrypted_estate_in;
pub use encrypted_estate_in::encrypted_estate_in;

mod manifest_records_encrypted;
use manifest_records_encrypted::manifest_records_encrypted;

mod manifest_shape_check;
use manifest_shape_check::manifest_shape_check;

mod remove_backup_record;
use remove_backup_record::remove_backup_record;

mod list_backup_temps;
use list_backup_temps::list_backup_temps;

mod unlink_backup_temps;
use unlink_backup_temps::unlink_backup_temps;

mod check_record_removal;
use check_record_removal::check_record_removal;

mod remove_checked_record;
use remove_checked_record::remove_checked_record;

mod is_backup_temp_name;
use is_backup_temp_name::is_backup_temp_name;

// ── Harness pair (fenced) ───────────────────────────────────────────────────
//
// WHY THE HARNESS PAIR IS FENCED
// The pair is for scratch estates, which a caller converts and then deletes.
// It needs a key file in its scratch directory and no backup: a backup record
// per scratch estate would pile up in the user's home.
// So these two functions keep no backup, live behind the `harness-keyfile`
// feature, and are absent from shipping builds. They still hold K-1
// and K-2: they never regenerate a key that exists and never delete, replace
// or follow anything at the key path. A caller that reuses a directory
// removes its own scratch directory first.

#[cfg(feature = "harness-keyfile")]
mod load_or_create_install_key;
#[cfg(feature = "harness-keyfile")]
pub use load_or_create_install_key::load_or_create_install_key;

#[cfg(feature = "harness-keyfile")]
mod write_install_key;
#[cfg(feature = "harness-keyfile")]
pub use write_install_key::write_install_key;

// ── Windows FFI (std-only, K-10 and K-5's registry form) ────────────────────

#[cfg(windows)]
mod windows_ffi;
