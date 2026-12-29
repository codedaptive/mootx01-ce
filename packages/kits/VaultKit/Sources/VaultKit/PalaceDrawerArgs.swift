import Foundation

/// The MemPalace `add_drawer` arguments for one note: the native arg values
/// plus the encoded content. Plain strings (the wire layer wraps them in
/// JSON), `Equatable` so the arg-building test asserts an exact mapping.
public struct PalaceDrawerArgs: Sendable, Equatable {
    /// The `wing` argument — the project/top-level grouping.
    public let wing: String
    /// The `room` argument — the aspect/sub-grouping.
    public let room: String
    /// The `content` argument — verbatim body plus the fenced envelope.
    public let content: String
    /// The `source_file` metadata argument — the note's stable source key.
    public let sourceFile: String
    /// The `added_by` metadata argument — the pump actor id (provenance).
    public let addedBy: String

    public init(wing: String, room: String, content: String, sourceFile: String, addedBy: String) {
        self.wing = wing
        self.room = room
        self.content = content
        self.sourceFile = sourceFile
        self.addedBy = addedBy
    }
}
