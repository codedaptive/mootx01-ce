import AriaMCPWire
import Foundation

/// Typed intermediate for the S3 full-record shape (§11.6).
/// The subject line is present only when subject is non-nil.
public struct FullRecordData: Sendable {
    public let id: String
    public let room: String
    public let wing: String
    public let subject: String?
    public let filedAt: String       // ISO-8601 with Z
    public let eventTime: String     // ISO-8601 with Z
    public let state: String
    public let trust: String
    public let sensitivity: String
    public let exportability: String
    public let confirmation: String
    public let lineageID: String
    /// Confirmed-active tunnels only; capped at 50 in the renderer.
    public let tunnels: [FullRecordTunnel]
    public let content: String

    public init(
        id: String, room: String, wing: String, subject: String? = nil,
        filedAt: String, eventTime: String,
        state: String, trust: String, sensitivity: String,
        exportability: String, confirmation: String,
        lineageID: String, tunnels: [FullRecordTunnel], content: String
    ) {
        self.id = id; self.room = room; self.wing = wing
        self.subject = subject
        self.filedAt = filedAt; self.eventTime = eventTime
        self.state = state; self.trust = trust
        self.sensitivity = sensitivity; self.exportability = exportability
        self.confirmation = confirmation; self.lineageID = lineageID
        self.tunnels = tunnels; self.content = content
    }
}
