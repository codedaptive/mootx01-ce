import Foundation

/// One gathered memory as the sequence and select slots read it: its id,
/// event time and placement. No body: bodies are read once, by
/// `hydrateUnits`, for what is returned.
public struct ComposedRow: Sendable, Equatable, Codable {
    /// The drawer's storage id, spelled as the estate stores it.
    public let id: String
    /// The drawer's event time (when the thing happened, never `filedAt`).
    public let eventTime: Date
    /// The wing of the drawer's room.
    public let wing: String
    /// The drawer's room.
    public let room: String

    /// Memberwise initializer.
    public init(id: String, eventTime: Date, wing: String, room: String) {
        self.id = id
        self.eventTime = eventTime
        self.wing = wing
        self.room = room
    }
}
