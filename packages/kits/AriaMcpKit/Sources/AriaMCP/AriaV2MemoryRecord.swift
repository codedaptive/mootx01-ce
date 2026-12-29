// One typed memory record the v2 memory backend returns.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire

public struct AriaV2MemoryRecord: Sendable, Equatable {
    public let memoryID: UUID
    public let subject: String?
    public let content: String
    public let wing: String
    public let room: String
    public let filedAt: Date
    public let eventTime: Date
    public let state: String
    public let trust: String
    public let sensitivity: String
    public let exportability: String
    public let confirmation: String
    public let lineageID: UUID
    public let provenance: String?
    public let context: String?
    public let isAuthorized: Bool
    /// Active linked tunnels for depth:full. Empty for depth:subject and
    /// depth:distilled. Sensitivity-filtered: tunnel sensitivity <= request
    /// ceiling, and far-endpoint drawer (when present) also <= ceiling.
    public let tunnels: [AriaV2TunnelRow]

    public init(memoryID: UUID, subject: String? = nil, content: String = "", wing: String = "", room: String = "", filedAt: Date, eventTime: Date, state: String = "active", trust: String = "verbatim", sensitivity: String = "normal", exportability: String = "private", confirmation: String = "unconfirmed", lineageID: UUID, provenance: String? = nil, context: String? = nil, isAuthorized: Bool = true, tunnels: [AriaV2TunnelRow] = []) {
        self.memoryID = memoryID
        self.subject = subject
        self.content = content
        self.wing = wing
        self.room = room
        self.filedAt = filedAt
        self.eventTime = eventTime
        self.state = state
        self.trust = trust
        self.sensitivity = sensitivity
        self.exportability = exportability
        self.confirmation = confirmation
        self.lineageID = lineageID
        self.provenance = provenance
        self.context = context
        self.isAuthorized = isAuthorized
        self.tunnels = tunnels
    }
}
