// shared_store_open_error.rs: `shared_store_open_error`, a failed shared-store lookup as the open paths' error.

use super::CorpusKitError;

pub(crate) fn shared_store_open_error(error: synapsekit::SynapseKitError) -> CorpusKitError {
    match error {
        synapsekit::SynapseKitError::StoreConfigurationMismatch(message) => {
            CorpusKitError::InvalidConfiguration(message)
        }
        synapsekit::SynapseKitError::SchemaStoreFailed(error) => {
            CorpusKitError::StoreUnavailable(error.to_string())
        }
        other => CorpusKitError::StoreUnavailable(format!("{other:?}")),
    }
}

#[cfg(test)]
#[path = "shared_store_open_error_tests.rs"]
mod tests;
