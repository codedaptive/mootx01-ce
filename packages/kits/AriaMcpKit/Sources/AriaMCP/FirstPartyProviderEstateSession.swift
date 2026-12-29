// FirstPartyProviderEstateSession.swift
import GeniusLocusKit

/// An estate session made available only to a stable first-party provider's
/// executor. The daemon (resident `aria-mcp` or `mootx01 serve`) supplies
/// one and may close and reopen the estate. The in-process owner passes its
/// own session to `FirstPartyInProcessProvider`, which fixes it for the life
/// of that instance. It is never a public MCP parameter or a ProductDock
/// capability.
public struct FirstPartyProviderEstateSession: Sendable {
    public let kit: GeniusLocusKit
    public let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }
}
