// codechi:test zit
//! Shared-registry tests: concurrent openers, sidecars and `open_shared`.

use super::*;

#[test]
fn concurrent_openers_on_one_storage_get_one_store() {
    const OPENERS: usize = 16;
    let storage = in_memory();
    let barrier = Barrier::new(OPENERS);
    let stores: Vec<Arc<VectorStore>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..OPENERS)
            .map(|_| {
                let storage = Arc::clone(&storage);
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    VectorStore::shared_for(storage, None).expect("concurrent opener")
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("opener thread")).collect()
    });
    assert!(stores.iter().all(|s| Arc::ptr_eq(s, &stores[0])), "concurrent openers got different stores");
}

#[test]
fn a_second_opener_with_a_different_sidecar_is_refused() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let storage = in_memory();
    let first = VectorStore::shared_for(Arc::clone(&storage), None).expect("first opener");
    let sidecar = scratch.path().join("estate.vectors.vec");
    match VectorStore::shared_for(Arc::clone(&storage), Some(sidecar)) {
        Err(SynapseKitError::StoreConfigurationMismatch(_)) => {}
        Err(other) => panic!("expected StoreConfigurationMismatch, got {other:?}"),
        Ok(_) => panic!("a second opener with a different sidecar was handed a store"),
    }
    // The same configuration still resolves to the first store.
    let again = VectorStore::shared_for(Arc::clone(&storage), None).expect("matching opener");
    assert!(Arc::ptr_eq(&first, &again));
}

#[test]
fn sidecars_are_compared_as_normalised_paths() {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().expect("create scratch dir");
    let directory = scratch.path().to_string_lossy().into_owned();
    let plain = PathBuf::from(format!("{directory}/estate.vectors.vec"));
    let storage = in_memory();
    let first = VectorStore::shared_for(Arc::clone(&storage), Some(plain.clone())).expect("first opener");

    // `/x/./y`, `/x/sub/../y` and `/x/y/` name the sidecar `/x/y` names.
    for spelling in [
        format!("{directory}/./estate.vectors.vec"),
        format!("{directory}/sub/../estate.vectors.vec"),
        format!("{directory}//estate.vectors.vec/"),
    ] {
        let store = VectorStore::shared_for(Arc::clone(&storage), Some(PathBuf::from(&spelling)))
            .unwrap_or_else(|e| panic!("{spelling} was not treated as {}: {e:?}", plain.display()));
        assert!(Arc::ptr_eq(&store, &first), "{spelling} resolved to a different store");
    }

    // A different path is a different sidecar, and is refused.
    for other in [
        format!("{directory}/other.vectors.vec"),
        format!("{directory}/sub/estate.vectors.vec"),
        format!("{directory}/../estate.vectors.vec"),
    ] {
        match VectorStore::shared_for(Arc::clone(&storage), Some(PathBuf::from(&other))) {
            Err(SynapseKitError::StoreConfigurationMismatch(_)) => {}
            Err(e) => panic!("expected StoreConfigurationMismatch for {other}, got {e:?}"),
            Ok(_) => panic!("{other} was handed the store opened with {}", plain.display()),
        }
    }
}

#[test]
fn open_shared_opens_the_schema_and_returns_the_shared_store() {
    let storage = in_memory();
    let opened = VectorStore::open_shared(Arc::clone(&storage)).expect("open_shared");
    assert_eq!(
        storage.current_schema_version_for(VectorStore::KIT_ID).expect("schema version"),
        VectorStore::schema_declaration().version,
        "open_shared did not open the schema"
    );
    let looked_up = VectorStore::shared_for(Arc::clone(&storage), None).expect("shared_for");
    assert!(Arc::ptr_eq(&opened, &looked_up), "open_shared and shared_for returned different stores");
    let reopened = VectorStore::open_shared(Arc::clone(&storage)).expect("second open_shared");
    assert!(Arc::ptr_eq(&opened, &reopened), "a second open_shared returned a different store");
}
