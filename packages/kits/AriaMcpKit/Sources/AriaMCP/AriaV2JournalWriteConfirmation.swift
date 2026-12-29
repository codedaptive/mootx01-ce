import AriaMCPWire
import ServingLib

/// The success reply of `moot_write_journal`.
///
/// `server` is the stored entry: `agent_name`, `entry` and `written_at`. The writer identity is
/// the server's; `written_at` comes back only when the caller sent no `entry_time`, because the
/// server then chose it. The entry text is the caller's `content` and never comes back.
enum AriaV2JournalWriteConfirmation {
    static func write(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let stored = server.objectValue ?? [:]
        var data: [String: JSONValue] = [:]
        if let agentName = stored["agent_name"] { data["agent_name"] = agentName }
        if arguments.objectValue?["entry_time"] == nil, let instant = stored["written_at"] {
            data["written_at"] = instant
        }
        return AriaV2WriteConfirmation(data: .object(data), text: "Wrote journal entry.")
    }
}
