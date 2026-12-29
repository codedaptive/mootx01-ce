// codechi:test rit
use super::*;

/// The serial import body (public import on an InMemory estate) and the sharded import (public
/// import on a scratch SQLite estate) assign identical stamps. 2,501 records are the minimum that
/// drives two production import slices; both paths persist them (2,513 chunks, six items filing
/// three each) for the per-chunk comparison. The input cannot shrink without the sharded path no
/// longer crossing a slice boundary, and the serial body is single-threaded.
#[test]
fn serial_and_sharded_import_assign_identical_stamps_on_an_empty_estate() {
    let _guard = shared_lock();
    assert_serial_and_sharded_import_agree(None, "empty estate");
}

/// The same comparison over one seed. The seed sits at the import's base instant with logical 3,
/// so the first item continues from it. The minimum 2,501-record input crosses two production
/// import slices and is persisted on both paths (2,514 chunks with the seed row; six items file
/// three chunks each, 12 extra chunks per estate). The input cannot shrink, as for the test above.
#[test]
fn serial_and_sharded_import_assign_identical_stamps_over_one_seed() {
    let _guard = shared_lock();
    let seed = HLC::new(IMPORT_BASE_MILLIS, 3, 1);
    assert_serial_and_sharded_import_agree(Some(seed), "seeded estate");
}
