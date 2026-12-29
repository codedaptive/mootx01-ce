import AriaMCPWire
import ServingLib

/// The success reply of `moot_file_memory`.
///
/// `server` is the filed drawer: `memory_id`, `wing`, `room`, `sensitivity` (the stored tier)
/// and `event_time` (the stored instant).
/// Data keeps the minted id and each value the server defaulted because the caller omitted it:
/// `placement.wing`, `sensitivity`, `event_time`. The room is always the caller's `location`,
/// so it never comes back. The text is exactly `filed memory <id>`, because moot-bridge,
/// Mootx01-App and aria-mcp-server parse it; a live grant never changes the tier filed, so it
/// adds nothing to the reply.
enum AriaV2FileMemoryConfirmation {
    static func file(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let sent = arguments.objectValue ?? [:]
        let filed = server.objectValue ?? [:]
        let memoryID = filed["memory_id"]?.stringValue ?? ""
        var data: [String: JSONValue] = ["memory_id": .string(memoryID)]
        if sent["wing"] == nil, let wing = filed["wing"] { data["placement"] = .object(["wing": wing]) }
        if sent["sensitivity"] == nil, let tier = filed["sensitivity"] { data["sensitivity"] = tier }
        if sent["event_time"] == nil, let instant = filed["event_time"] { data["event_time"] = instant }
        return AriaV2WriteConfirmation(data: .object(data), text: "filed memory \(memoryID)")
    }
}
