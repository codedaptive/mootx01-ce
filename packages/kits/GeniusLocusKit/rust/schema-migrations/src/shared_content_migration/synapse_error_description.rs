use synapsekit::SynapseKitError;

pub(super) fn synapse_error_description(error: SynapseKitError) -> String {
    let (name, detail) = match error {
        SynapseKitError::EmbeddingFailed(detail) => ("embeddingFailed", detail),
        SynapseKitError::ModelUnavailable(detail) => ("modelUnavailable", detail),
        SynapseKitError::StoreUnavailable(detail) => ("storeUnavailable", detail),
        SynapseKitError::SchemaStoreFailed(error) => ("schemaStoreFailed", error.to_string()),
        SynapseKitError::InvalidPayload(detail) => ("invalidPayload", detail),
        SynapseKitError::NonFiniteVector(detail) => ("nonFiniteVector", detail),
        SynapseKitError::StoreConfigurationMismatch(detail) => ("storeConfigurationMismatch", detail),
        SynapseKitError::DecodingFailure(detail) => ("decodingFailure", detail),
        SynapseKitError::EmbedFloatVocabMiss(detail) => ("embedFloatVocabMiss", detail),
    };
    format!("{name}({detail:?})")
}

#[cfg(test)]
#[path = "synapse_error_description_tests.rs"]
mod tests;
