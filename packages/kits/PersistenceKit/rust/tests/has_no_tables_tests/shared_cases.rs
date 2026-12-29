// codechi:test zit
use super::*;


#[test]
fn default_is_feature_gated() {
    let conformer = MinimalConformer::new();
    assert_eq!(
        conformer.has_no_tables(),
        Err(StorageError::FeatureGated { feature: "hasNoTables".to_string() })
    );
}

#[cfg(feature = "test-support")]
#[test]
fn wrappers_forward_facts_and_errors() {
    let fresh: Arc<dyn Storage> = Arc::new(new_inmemory());
    let populated: Arc<dyn Storage> = Arc::new(new_inmemory());
    populated.open(&schema(1, vec![table("t")])).expect("kit declares t");

    let armed = FaultCell::for_table("t");
    armed.arm(StorageError::BackendError { underlying: "armed query fault".to_string() });
    assert_eq!(
        FaultingStorage::new(fresh.clone(), armed.clone()).has_no_tables(),
        Ok(true),
        "FaultingStorage forwards true from a fresh store with a query fault armed"
    );
    assert_eq!(
        FaultingStorage::new(populated.clone(), armed.clone()).has_no_tables(),
        Ok(false),
        "FaultingStorage forwards false from a populated store with a query fault armed"
    );
    assert_eq!(
        BlockHandleOnlyStorage::new(fresh.clone()).has_no_tables(),
        Ok(true),
        "BlockHandleOnlyStorage forwards true"
    );
    assert_eq!(
        BlockHandleOnlyStorage::new(populated.clone()).has_no_tables(),
        Ok(false),
        "BlockHandleOnlyStorage forwards false"
    );

    let dir = ScratchDir::new("hnt_wrapper_error");
    let sqlite = Arc::new(sqlite_at(&dir.file("estate.sqlite")));
    sqlite.open(&schema(1, vec![table("t")])).expect("kit declares t");
    let inner: Arc<dyn Storage> = sqlite.clone();

    sqlite.fail_next_catalog_read_for_test();
    let through_faulting = FaultingStorage::new(inner.clone(), FaultCell::for_table("nothing"))
        .has_no_tables();
    assert!(
        matches!(through_faulting, Err(StorageError::BackendError { .. })),
        "FaultingStorage forwards the inner catalog error: {through_faulting:?}"
    );

    sqlite.fail_next_catalog_read_for_test();
    let through_block_only = BlockHandleOnlyStorage::new(inner.clone()).has_no_tables();
    assert!(
        matches!(through_block_only, Err(StorageError::BackendError { .. })),
        "BlockHandleOnlyStorage forwards the inner catalog error: {through_block_only:?}"
    );
}
