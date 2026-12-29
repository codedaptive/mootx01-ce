import Foundation

// MARK: - WidgetSnapshot / WidgetSnapshotStore  (recall widget projection)
//
// The recall widget runs in its own process and must never open the estate
// (one estate, one host). The widget renders a DERIVED PROJECTION, never
// canonical storage. The app writes this snapshot from drawers it has already
// passed through the §6.2 export gate, the same gate every public projection
// uses. `WidgetSnapshot.from(drawers:)` filters nothing and projects the drawers
// it is given, so the gate sits with the caller. The widget's TimelineProvider
// only reads.
//
// One JSON file in the app-group container, written atomically. A corrupt or
// absent file reads as nil: the widget shows its empty state, never crashes,
// and never touches the estate.

/// What the recall widget renders: the export-gated drawers the app projected
/// into the snapshot, in the order it gave them.
public struct WidgetSnapshot: Codable, Sendable, Equatable {

    public struct Entry: Codable, Sendable, Equatable, Identifiable {
        /// Drawer id — stable, the same id recall and every other surface use.
        public let id: String
        /// Content preview: `RecalledDrawer.excerpt`, which is the body when the
        /// drawer carries one, else the search excerpt, else the subject. A search
        /// row carries an excerpt when the rerank picked one, capped at 512 unicode
        /// scalars (`AriaV2Envelope.compactTextScalarLimit`). A list row carries no
        /// excerpt, so a drawer taken from a list previews as its subject. The
        /// widget view truncates further as the family size requires.
        public let content: String
        /// The drawer's room, shown as the entry's caption. `from(drawers:)` writes
        /// `RecalledDrawer.room`, or `""` when it is absent. Search and list rows
        /// carry no placement, so a drawer taken from a recall gets `""`; only a
        /// drawer hydrated at memory-get depth `full` carries its room.
        public let room: String

        public init(id: String, content: String, room: String) {
            self.id = id
            self.content = content
            self.room = room
        }
    }

    public let entries: [Entry]
    /// When the app last refreshed the projection.
    public let updatedAt: Date

    public init(entries: [Entry], updatedAt: Date) {
        self.entries = entries
        self.updatedAt = updatedAt
    }

    /// Project recall results (already export-gated by the caller) into
    /// snapshot entries, preserving recall order.
    public static func from(drawers: [RecalledDrawer], updatedAt: Date) -> WidgetSnapshot {
        WidgetSnapshot(
            entries: drawers.map { Entry(id: $0.id, content: $0.excerpt, room: $0.room ?? "") },
            updatedAt: updatedAt)
    }
}

public struct WidgetSnapshotStore: Sendable {

    /// The snapshot file. Lives beside (not inside) the ShareInbox spool.
    public let fileURL: URL

    /// Open (creating the directory if needed) a store rooted at an explicit
    /// directory. Tests use temp directories; production uses `groupStore()`.
    public init(directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        self.fileURL = directory.appendingPathComponent("WidgetSnapshot.json")
    }

    /// The production store in the app-group container. Fails explicitly
    /// when the group container is unavailable (same posture as the spool).
    public static func groupStore() throws -> WidgetSnapshotStore {
        guard let container = FileManager.default.containerURL(
            forSecurityApplicationGroupIdentifier: ShareInboxSpool.appGroupID) else {
            throw ShareInboxSpool.SpoolError.groupContainerUnavailable(ShareInboxSpool.appGroupID)
        }
        return try WidgetSnapshotStore(
            directory: container.appendingPathComponent("WidgetProjection", isDirectory: true))
    }

    /// Atomic write so the widget process never reads a half-written file.
    public func write(_ snapshot: WidgetSnapshot) throws {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        try encoder.encode(snapshot).write(to: fileURL, options: .atomic)
    }

    /// nil on absent or undecodable snapshot — the widget's empty state.
    public func read() -> WidgetSnapshot? {
        guard let data = try? Data(contentsOf: fileURL) else { return nil }
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        return try? decoder.decode(WidgetSnapshot.self, from: data)
    }
}
