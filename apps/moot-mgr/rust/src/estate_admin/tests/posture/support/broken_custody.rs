// `broken_custody_in_memory`: the shared body of the gate f tests in gates.rs.

use persistence_kit::install_key_path;

use super::case::Case;
use super::catalog_fixtures::{write_default_estate, CatalogState};
use super::file_snapshot::snapshot;
use crate::admin_payloads::EstateBackendKind;
use crate::estate_admin::tests::support::TEST_NOW_SECS;
use crate::NewEstatePostureSource;

/// Gate f, shared body. A directory at db.key breaks custody. InMemory storage construction
/// succeeds, changes nothing under the estates directory, and writes no backup record.
pub(crate) fn broken_custody_in_memory(tag: &str, state: CatalogState, source: NewEstatePostureSource) {
    let case = Case::new(tag);
    write_default_estate(state);
    let estates = case.estates();
    std::fs::create_dir_all(install_key_path(&estates)).expect("a directory at the key path");
    std::fs::write(install_key_path(&estates).join("marker"), b"keep").expect("a marker inside");
    let before = snapshot(&estates);

    let admin = case.admin(source);
    // Storage construction returns no result with an `ok` field, so there is no
    // `result.ok` assertion here. This `.expect` carries it: it fails on the same error a
    // refused provision would report.
    let (_new_database, store, storage) = admin
        .make_storage(EstateBackendKind::InMemory, uuid::Uuid::new_v4(), TEST_NOW_SECS)
        .expect("an InMemory estate does not read the custody");
    drop(store);
    drop(storage);
    drop(admin);

    assert_eq!(
        snapshot(&estates),
        before,
        "an InMemory provision touches no file under the estates directory"
    );
    assert!(!case.backup().exists(), "and writes no backup record");
}
