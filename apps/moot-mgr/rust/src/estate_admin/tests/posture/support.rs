// Setup shared by the posture tests: the host start instant, the per-test `Case`
// (support/case.rs), the catalog fixtures (support/catalog_fixtures.rs), the estate files and
// the key (support/estate_files.rs), opening an estate file (support/estate_open.rs),
// directory snapshots (support/file_snapshot.rs) and the gate f body (support/broken_custody.rs).
// The setup is one module split across support/ because in one file it would pass the
// 150-line limit (small-files rule 3); the tests import it only through this file.

mod broken_custody;
mod case;
mod catalog_fixtures;
mod estate_files;
mod estate_open;
mod file_snapshot;

pub(crate) use broken_custody::broken_custody_in_memory;
pub(crate) use case::Case;
pub(crate) use catalog_fixtures::{
    write_catalog_with_other_estate_active, write_default_estate, CatalogState,
};
pub(crate) use estate_files::{
    assert_ciphertext, assert_no_directory_key, assert_plaintext, estate_file,
    make_sqlite_storage, read_bytes,
};
pub(crate) use estate_open::{assert_makes_ciphertext, open_plaintext};

/// The host start instant, in epoch seconds, as the uptime base.
pub(crate) const HOST_NOW: f64 = 1_700_000_000.0;
