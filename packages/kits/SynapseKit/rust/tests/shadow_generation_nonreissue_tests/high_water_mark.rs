// codechi:test zit
//! An abandoned number stays the high-water mark through publish and the next begin.

use super::*;

/// A shadow begun after an abandon publishes normally: its number becomes the
/// serving generation, and the next begin allocates the number after it.
#[test]
fn abandon_then_publish_then_begin() {
    const MODEL: &str = "nonreissue-publish";
    let (_scratch, path) = tmp_db();
    let (store, _storage) = open_store_with_storage(&path);
    add_float(&store, "serving-0", &[1.0, 0.0, 0.0, 0.0], MODEL);

    assert_eq!(begin(&store, MODEL), Some(1), "the first shadow must be generation 1");
    store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    assert_eq!(
        begin(&store, MODEL),
        Some(2),
        "begin after abandon must not reissue the abandoned generation 1"
    );

    add_float(&store, "shadow-0", &[0.0, 1.0, 0.0, 0.0], MODEL);
    store
        .publish_shadow_generation(&[MODEL])
        .expect("publish shadow");
    assert_eq!(
        store.serving_generation(MODEL).expect("serving generation"),
        2,
        "publish must promote shadow generation 2 to serving"
    );
    assert_eq!(
        begin(&store, MODEL),
        Some(3),
        "begin after publishing generation 2 must allocate 3"
    );
}

/// Abandon leaves the registry row (serving, abandoned number, 'abandoned'),
/// and that row is not a building shadow: publish does nothing, reclaim leaves
/// the row as it is, a write lands at the serving generation, and
/// `building_shadow_generations` does not list the model.
#[test]
fn abandon_keeps_high_water_mark() {
    const MODEL: &str = "nonreissue-high-water";
    const LATE: &str = "late-after-abandon";
    let (_scratch, path) = tmp_db();
    let (store, storage) = open_store_with_storage(&path);
    add_float(&store, "serving-0", &[1.0, 0.0, 0.0, 0.0], MODEL);

    assert_eq!(begin(&store, MODEL), Some(1), "the first shadow must be generation 1");
    store
        .abandon_shadow_generation(&[MODEL])
        .expect("abandon shadow");
    let abandoned_row = Some((0, Some(1), Some("abandoned".to_string())));
    assert_eq!(
        registry_row(&storage, MODEL),
        abandoned_row,
        "abandon must record (serving 0, shadow 1, 'abandoned') in the registry"
    );

    store
        .publish_shadow_generation(&[MODEL])
        .expect("publish over an abandoned shadow");
    assert_eq!(
        store.serving_generation(MODEL).expect("serving generation"),
        0,
        "publish over an abandoned shadow must leave serving at 0"
    );

    store
        .reclaim_superseded_generations(None)
        .expect("reclaim");
    assert_eq!(
        registry_row(&storage, MODEL),
        abandoned_row,
        "reclaim must leave the abandoned registry row unchanged"
    );

    add_float(&store, LATE, &[0.0, 0.6, 0.8, 0.0], MODEL);
    assert_eq!(
        raw_generations_for_item(&storage, MODEL, LATE),
        vec![0],
        "a write after abandon must land at serving generation 0"
    );

    let building = store
        .building_shadow_generations()
        .expect("list building shadows");
    assert!(
        !building.contains_key(MODEL),
        "an abandoned shadow must not be listed as building; got {building:?}"
    );
}
