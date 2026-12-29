// FirstPartyApplicationService.swift

import AriaMCPWire
import ServingLib

/// Optional application-owned operations on the authenticated first-party lane.
/// The transport authenticates and seals responses; the application owns sync.
public protocol FirstPartyApplicationService: Sendable {
    func handle(_ request: JSONRPCRequest) async -> JSONRPCResponse?
    func shutdown() async
}
