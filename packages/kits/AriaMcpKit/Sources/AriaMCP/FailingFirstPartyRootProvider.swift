// FailingFirstPartyRootProvider.swift

/// A provider that always fails. Tests inside AriaMCP use it to prove the lane
/// stays closed on every credential fault rather than degrading to an
/// unauthenticated path.
struct FailingFirstPartyRootProvider: FirstPartyRootProviding {
    private let error: FirstPartyAuthError
    let credentialGeneration: UInt64

    init(error: FirstPartyAuthError, credentialGeneration: UInt64 = 1) {
        self.error = error
        self.credentialGeneration = credentialGeneration
    }

    func installationRoot() async throws -> [UInt8] { throw error }
}
