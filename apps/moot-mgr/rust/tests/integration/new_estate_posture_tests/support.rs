// Setup shared by the new_estate_posture integration tests: the fixed instants and strings,
// and the pieces under support/ (the per-test `Case`, the catalog fixtures, provisioning,
// the estate files and the key, directory snapshots, and opening an estate file).
// The setup is one module split across support/ because in one file it would pass the
// 150-line limit (small-files rule 3); the tests import it only through this file.

mod case;
mod catalog;
mod files;
mod open;
mod provision;
mod relative_estates;
mod snapshot;

pub(crate) use case::Case;
pub(crate) use catalog::{write_catalog_with_other_estate_active, write_default_estate, CatalogState};
pub(crate) use files::{
    assert_directory_key, assert_no_directory_key, assert_plaintext, backup_records, estate_file,
    estate_file_ids,
};
pub(crate) use provision::{
    assert_key_unavailable, assert_provisions_ciphertext, provision_sqlite, request,
};
pub(crate) use relative_estates::RelativeEstates;
pub(crate) use snapshot::snapshot;

/// The instant, in epoch seconds, passed directly to the admin engine's provision.
pub(crate) const NOW: i64 = 1_700_000_000;
/// The host start instant, in epoch seconds, as the uptime base.
pub(crate) const HOST_NOW: f64 = 1_700_000_000.0;
/// The `created` stamp written into every fixture manifest. The catalog never reads the clock.
pub(crate) const CREATED: &str = "2026-10-28T00:00:00Z";
/// The control token: 32 characters, over the 16-character minimum the control surface honours.
pub(crate) const TOKEN: &str = "0123456789abcdef0123456789abcdef";
/// The first 16 bytes of every plaintext SQLite file. An encrypted file starts with other bytes.
pub(crate) const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";
