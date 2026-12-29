use super::synapse_error_description;
use persistence_kit::StorageError;
use synapsekit::SynapseKitError;

#[test]
fn synapse_error_description_names_schema_store_failed() {
    for (row, error, expected) in [
        (
            "SchemaStoreFailed",
            SynapseKitError::SchemaStoreFailed(StorageError::BackendUnavailable {
                reason: "disk gone".into(),
            }),
            "schemaStoreFailed(\"backend unavailable: disk gone\")",
        ),
        (
            "EmbeddingFailed",
            SynapseKitError::EmbeddingFailed("x".into()),
            "embeddingFailed(\"x\")",
        ),
    ] {
        assert_eq!(synapse_error_description(error), expected, "{row}");
    }
}
