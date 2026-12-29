import SynapseKit

func sharedStoreOpenError(_ error: SynapseKitError) -> any Error {
    switch error {
    case .storeConfigurationMismatch(let message):
        return CorpusKitError.invalidConfiguration(message)
    case .schemaStoreFailed(let storageError):
        return CorpusKitError.storeUnavailable(storageError.description)
    default:
        return error
    }
}
