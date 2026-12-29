// codechi:test zit
//! Begin, abandon, begin never reissues a number, in one process or across reopen.

use super::*;

/// Begin, abandon, begin on a model serving generation 0: the second begin
/// allocates 2, not the abandoned 1.
#[test]
fn begin_abandon_begin_never_reissues() {
    const MODEL: &str = "nonreissue-same-process";
    let (_scratch, path) = tmp_db();
    let (store, _storage) = open_store_with_storage(&path);

    assert_eq!(begin(&store, MODEL), Some(1), "the first shadow must be generation 1");
    store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    assert_eq!(
        begin(&store, MODEL),
        Some(2),
        "begin after abandon must not reissue the abandoned generation 1"
    );
}

/// The high-water mark survives a reopen: after begin and abandon in one
/// process, a begin on a fresh store over the same file allocates 2.
#[test]
fn begin_abandon_begin_never_reissues_across_reopen() {
    const MODEL: &str = "nonreissue-reopen";
    let (_scratch, path) = tmp_db();

    let (store, storage) = open_store_with_storage(&path);
    assert_eq!(begin(&store, MODEL), Some(1), "the first shadow must be generation 1");
    store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    drop(store);
    drop(storage);

    let (store, _storage) = open_store_with_storage(&path);
    assert_eq!(
        begin(&store, MODEL),
        Some(2),
        "begin after abandon and reopen must not reissue the abandoned generation 1"
    );
}
