import Foundation
import AriaMCP
import ServingLib

/// What a completed activation proved.
public struct ProviderActivation: Sendable, Equatable {
    /// The judged eligibility.
    public let eligibility: ProviderEligibility
    /// Whether the installation root was found or minted.
    public let rootProvenance: InstallationRoot.Provenance
    /// The durable generations after activation.
    public let generations: ProviderGenerations
    /// The published schema-3 descriptor.
    public let descriptor: FirstPartyDescriptor
    /// The schema-3 version vector companion that was published alongside the descriptor.
    public let versionVector: ProviderVersionVector

    public init(
        eligibility: ProviderEligibility,
        rootProvenance: InstallationRoot.Provenance,
        generations: ProviderGenerations,
        descriptor: FirstPartyDescriptor,
        versionVector: ProviderVersionVector
    ) {
        self.eligibility = eligibility
        self.rootProvenance = rootProvenance
        self.generations = generations
        self.descriptor = descriptor
        self.versionVector = versionVector
    }
}
