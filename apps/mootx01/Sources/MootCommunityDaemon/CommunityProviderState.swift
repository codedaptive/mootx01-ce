// CommunityProviderState.swift
// The live instance and estate UUIDs carried into every contract-identity response.

import Foundation

/// The live instance and estate UUIDs produced by `DaemonProvider.activate`.
///
/// These are carried into `CommunityContractDispatch` so every
/// `moot_community_contract_identity` response reflects the real, currently
/// active daemon identity — not a hard-coded sentinel.
public struct CommunityProviderState: Sendable {
    /// UUID of this daemon process's signed provider instance.
    /// Source: `ProviderActivation.descriptor.instanceIdentifier`.
    public let instanceIdentifier: UUID

    /// UUID of the estate this daemon is hosting.
    /// Source: `ProviderActivation.descriptor.estateIdentifier`.
    public let estateIdentifier: UUID

    /// Designated initializer.
    public init(instanceIdentifier: UUID, estateIdentifier: UUID) {
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
    }
}
