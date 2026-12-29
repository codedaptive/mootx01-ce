import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// One temporal-recall match.
public struct TemporalMatch: Sendable, Equatable, Codable {
    public let id: String
    public let room: String
    public let content: String
    /// The drawer's event time in UTC ISO8601, or nil when it carried none.
    public let eventTime: String?
    /// Whether the drawer's event time fell inside the applied window(s)
    /// (at the applied pad — see `padDays`).
    public let inWindow: Bool
    /// Sliding-window distance: 0 = inside the stated window; n = inside
    /// only after widening by ±n days (ruling Q2, cap ±10); nil = outside
    /// every padded window (loose-mode tail rows only).
    public let padDays: Int?
    /// The GLK span hit of the recall hit this row came from. `nil` where the
    /// row has no recall hit, the hit was withheld (no drawer), or the hit
    /// had none.
    public let spanHit: SpanRerankHit?
    public init(id: String, room: String, content: String,
                eventTime: String?, inWindow: Bool, padDays: Int? = nil,
                spanHit: SpanRerankHit? = nil) {
        self.id = id
        self.room = room
        self.content = content
        self.eventTime = eventTime
        self.inWindow = inWindow
        self.padDays = padDays
        self.spanHit = spanHit
    }
}
