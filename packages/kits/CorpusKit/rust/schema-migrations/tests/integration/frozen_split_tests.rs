use crate::support::{schema_test_storage, version};
use crate::upgrade_support::upgrade;
use corpus_kit_schema_migrations::legacy_profiles::{legacy_attached_profile, legacy_standalone_profile};
use corpus_kit_schema_migrations::split_components::{
    split_attached_components, split_component, split_standalone_components,
};
use std::sync::Arc;

#[test]
fn frozen_split_components_pin_versions() {
    let attached = vec![
        ("CorpusKitIndexState", 5),
        ("CorpusKitProviderCoverage", 1),
        ("CorpusKitProviderConfiguration", 1),
        ("InvertedIndexStore", 1),
        ("CorpusKitBasis", 5),
        ("CorpusKitCounts", 4),
    ];
    let mut standalone = vec![("CorpusKitSyncEngineState", 1), ("CorpusKitDocuments", 2)];
    standalone.extend(attached.iter().copied());
    #[cfg(feature = "standalone-passages")]
    standalone.push(("CorpusKitIndexConfiguration", 1));

    for (components, expected) in [
        (split_attached_components(), &attached),
        (split_standalone_components(), &standalone),
    ] {
        assert_eq!(
            components.iter().map(|component| (component.kit_id.as_str(), component.version)).collect::<Vec<_>>(),
            *expected,
        );
        for &(kit, frozen_version) in expected {
            let component = split_component(kit).unwrap();
            assert_eq!((component.kit_id.as_str(), component.version), (kit, frozen_version));
        }
    }
    #[cfg(feature = "standalone-passages")]
    {
        let component = split_component("CorpusKitPassages").unwrap();
        assert_eq!((component.kit_id.as_str(), component.version), ("CorpusKitPassages", 1));
    }
}

#[test]
fn pre_split_bootstrap_stamps_frozen_split_versions() {
    let mut failed = Vec::new();
    for (case, profile, components, profile_version) in [
        ("attached", legacy_attached_profile(), corpus_kit::attached_component_declarations(), 17),
        ("standalone", legacy_standalone_profile(false), corpus_kit::standalone_component_declarations(),
            if cfg!(feature = "standalone-passages") { 21 } else { 20 }),
    ] {
        let outcome = std::panic::catch_unwind(|| {
            let (_scratch, storage) = schema_test_storage(case);
            storage.migrate(&profile).unwrap();
            assert_eq!(version(storage.as_ref(), &profile.kit_id), profile_version, "{case}: initial profile");
            for component in &components {
                assert_eq!(version(storage.as_ref(), &component.kit_id), 0, "{case}: pre-split {}", component.kit_id);
            }
            upgrade(Arc::clone(&storage)).unwrap();
            for component in &components {
                assert_eq!(version(storage.as_ref(), &component.kit_id), component.version, "{case}: {}", component.kit_id);
            }
            assert_eq!(version(storage.as_ref(), &profile.kit_id), components.iter().map(|component| component.version).sum::<i32>(), "{case}: profile");
        });
        if outcome.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
