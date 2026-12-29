import Foundation
import ServingLib

/// Static configuration for one provider instance.
public struct DaemonProviderConfiguration: Sendable, Equatable {
    /// This process's instance identity.
    public let instanceIdentifier: UUID
    /// The daemon binary's marketing version.
    public let binaryVersion: String
    /// Capability wire spellings this provider will advertise.
    public let capabilities: [String]
    /// Optional proof-context UUID string (see `ProviderRootLayout.resolve`).
    public let proofContext: String?
    /// The schema-3 version vector for this build.  Defaults to the module's
    /// compile-time `.current` vector.
    public let versionVector: ProviderVersionVector

    public init(
        instanceIdentifier: UUID,
        binaryVersion: String,
        capabilities: [String],
        proofContext: String? = nil,
        versionVector: ProviderVersionVector = .current
    ) {
        self.instanceIdentifier = instanceIdentifier
        self.binaryVersion = binaryVersion
        self.capabilities = capabilities.sorted()
        self.proofContext = proofContext
        self.versionVector = versionVector
    }
}
