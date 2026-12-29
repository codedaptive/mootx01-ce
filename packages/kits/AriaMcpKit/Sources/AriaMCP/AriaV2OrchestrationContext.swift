// AriaV2OrchestrationContext.swift — the per-call orchestration context.

import AriaMCPWire
import Foundation

public struct AriaV2OrchestrationContext: Sendable {
    public let estateID: UUID
    public let serverIdentity: String
    public let sessionID: String
    public let now: @Sendable () -> Date

    public init(
        estateID: UUID,
        serverIdentity: String,
        sessionID: String,
        now: @escaping @Sendable () -> Date = { Date() }
    ) {
        self.estateID = estateID
        self.serverIdentity = serverIdentity
        self.sessionID = sessionID
        self.now = now
    }
}
