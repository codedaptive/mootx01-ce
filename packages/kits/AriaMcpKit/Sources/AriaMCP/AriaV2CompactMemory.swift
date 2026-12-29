// AriaV2CompactMemory.swift — one compact memory row of an orchestration reply.

import AriaMCPWire
import Foundation

public struct AriaV2CompactMemory: Sendable, Equatable {
    public let memoryID: UUID
    public let subject: String?
    public let score: Double?
    public let provenance: String?
    public let context: String?
    public let excerpt: String?
    /// When the memory's event happened; every row the AI picks from carries
    /// it.
    public let eventTime: Date?

    public init(
        memoryID: UUID, subject: String? = nil, score: Double? = nil,
        provenance: String? = nil, context: String? = nil, excerpt: String? = nil,
        eventTime: Date? = nil
    ) {
        self.memoryID = memoryID; self.subject = subject; self.score = score
        self.provenance = provenance; self.context = context; self.excerpt = excerpt
        self.eventTime = eventTime
    }
}
