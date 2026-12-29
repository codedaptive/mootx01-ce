import AriaMCPWire
import ServingLib

/// The derived-signal maintenance receipt as a write reply carries it, under
/// R-370: a receipt key that echoes a sent argument goes. On `moot_reindex`,
/// `scope` and `lanes` appear only when the call omitted them, and `topics` (always
/// `cycle`, not an argument there) is always present. On the palace and JSON
/// imports, `topics` appears only when the call omitted it, and `scope` (`import`)
/// and `lanes` (`all`), which the imports fix, are always present. The receipt the
/// server stores for `moot_rebuild_status` keeps all three; it is built by the
/// data-mobility authority, not here.
enum AriaV2MaintenanceReply {
    /// `moot_reindex`: `{state, maintenance}`, the maintenance receipt without
    /// the `scope` and `lanes` the call sent. The text is the receipt's.
    static func reindex(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        var data = server.objectValue ?? [:]
        let maintenance = data["maintenance"]
        if let maintenance {
            data["maintenance"] = receipt(maintenance, arguments: arguments, echoes: ["scope", "lanes"])
        }
        return .init(data: .object(data), text: text(maintenance))
    }

    /// The receipt without each key of `echoes` the call sent as an argument.
    static func receipt(_ maintenance: JSONValue, arguments: JSONValue, echoes: [String]) -> JSONValue {
        let sent = arguments.objectValue ?? [:]
        return .object((maintenance.objectValue ?? [:]).filter { !(echoes.contains($0.key) && sent[$0.key] != nil) })
    }

    /// The receipt's counts as one sentence, and whether wing LSA is off
    /// (`lsa_lane: disabled`).
    static func text(_ maintenance: JSONValue?) -> String {
        let receipt = maintenance?.objectValue ?? [:]
        func count(_ key: String) -> Int64 { receipt[key]?.integerValue ?? 0 }
        return "Rebuilt \(count("rebuilt_wing_count")) dense wings and \(count("lexicon_wing_count")) lexicons;"
            + " topics rebuilt in \(count("topic_room_count")) rooms, owed in \(count("owed_topic_room_count"))."
            + (receipt["lsa_lane"] == .string("disabled") ? " Wing LSA is disabled." : "")
    }
}
