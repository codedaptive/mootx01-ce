use super::*;
use persistence_kit::StorageError;
use synapsekit::SynapseKitError;

#[test]
fn shared_store_open_error_maps_each_lookup_failure() {
    let cases = [
        (
            SynapseKitError::SchemaStoreFailed(StorageError::FrozenSchemaRequiresMigration {
                kit_id: "SynapseKit".to_string(),
                stored_version: 1,
                declared_version: 2,
            }),
            CorpusKitError::StoreUnavailable(
                "frozen schema requires migration: SynapseKit; run mootx01 upgrade".to_string(),
            ),
        ),
        (
            SynapseKitError::StoreConfigurationMismatch("sidecar differs".to_string()),
            CorpusKitError::InvalidConfiguration("sidecar differs".to_string()),
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(shared_store_open_error(input), expected);
    }
}
