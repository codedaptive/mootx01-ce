// Test-only seams on `EstateAdmin`, compiled under `cfg(test)` or the off-by-default
// `test-support` feature (see estate_admin.rs's `mod test_support`). They add no
// production path.

use genius_locus_kit::NewEstateDatabase;

use super::new_database::new_sqlite_database;
use super::{AdminError, EstateAdmin};

impl EstateAdmin {
    /// Test seam only: compiled under `cfg(test)` or the off-by-default `test-support`
    /// feature, like `with_lifetime`. It returns exactly what `make_storage`'s SQLite arm
    /// gets for `path` (GLK's `NewEstateDatabase` token, or the refusal), and adds no
    /// production path. It exists because the new-SQLite-database refusal twins call GLK's
    /// classifier on real files, so they are integration tests
    /// (tests/integration/estate_admin_new_database_tests.rs, R-365, Kong finding #2), and
    /// the integration crate cannot reach the private `new_sqlite_database`.
    pub fn new_sqlite_database_for_test(path: &str) -> Result<NewEstateDatabase, AdminError> {
        new_sqlite_database(path)
    }
}
