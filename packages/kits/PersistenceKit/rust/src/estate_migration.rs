//! estate_migration.rs — re-export of the `estate-encryption` crate.
//!
//! The conversion itself lives in `packages/libs/EstateEncryption/rust`, which
//! the benchmark harness also consumes: one implementation per port, the two
//! ports the same shape.
//!
//! This module keeps the names PersistenceKit callers already use and maps the
//! crate's `MigrationError` onto `StorageError`, which is the only thing that
//! differs between the crate's surface and this kit's.

pub use estate_encryption::{
    all_table_counts as ee_all_table_counts, assert_integrity as ee_assert_integrity,
    detect_estate_file_state, export_encrypted_copy as ee_export_encrypted_copy, key_hex,
    remove_database, table_counts_description,
    verification_counts as ee_verification_counts,
    verify_encrypted_copy as ee_verify_encrypted_copy, DaemonControl, EstateFileState,
    MigrationError, SiblingOutcome, SwapOutcome, TrashItem, VerificationCounts,
    PLAINTEXT_SQLITE_MAGIC,
};

mod all_table_counts;
mod assert_integrity;
mod export_encrypted_copy;
mod legacy_swap;
mod swap_in_encrypted_copy;
mod verification_counts;
mod verify_encrypted_copy;

pub use all_table_counts::all_table_counts;
pub use assert_integrity::assert_integrity;
pub use export_encrypted_copy::export_encrypted_copy;
pub use legacy_swap::LegacySwap;
pub use swap_in_encrypted_copy::swap_in_encrypted_copy;
pub use verification_counts::verification_counts;
pub use verify_encrypted_copy::verify_encrypted_copy;
