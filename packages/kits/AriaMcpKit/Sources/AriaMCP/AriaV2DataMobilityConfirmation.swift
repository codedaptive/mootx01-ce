import AriaMCPWire
import ServingLib

/// The success replies of the data-mobility writes, which echo nothing the caller
/// sent: each keeps the ids the server minted, the counts and receipts of what it
/// wrote, and a value the server defaulted only when the call omitted its
/// argument. Reclassify is in
/// `+Reclassify`, the vault writes in `+Vault`; `moot_reindex` is
/// `AriaV2MaintenanceReply.reindex`.
///
/// `arguments` is the caller's object (an absent key was omitted); `server` is the
/// authority's outcome data (`AriaV2DataMobilityOutcome.data`).
enum AriaV2DataMobilityConfirmation {
    /// The write reply for `tool`, or nil for a data-mobility read, whose
    /// outcome is its reply.
    static func reply(tool: String, arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation? {
        switch tool {
        case "moot_reindex": return AriaV2MaintenanceReply.reindex(arguments: arguments, server: server)
        case "moot_reclassify_fdc": return reclassify(arguments: arguments, server: server)
        case "moot_palace_import": return palaceImport(arguments: arguments, server: server)
        case "moot_json_import": return jsonImport(arguments: arguments, server: server)
        case "moot_file_dataset": return fileDataset(arguments: arguments, server: server)
        case "moot_vault_export": return vaultExport(arguments: arguments, server: server)
        case "moot_vault_import": return vaultImport(arguments: arguments, server: server)
        case "moot_vault_reconcile": return vaultReconcile(arguments: arguments, server: server)
        default: return nil
        }
    }

    /// The minted dataset and handle ids, the column and row counts written, the
    /// signature status, and the sensitivity tier only when the call omitted it.
    /// The name, location and wing repeat the call's arguments.
    static func fileDataset(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        var kept: Set<String> = ["dataset_id", "handle_memory_id", "columns", "rows", "signatures"]
        if arguments.objectValue?["sensitivity"] == nil { kept.insert("sensitivity") }
        return .init(data: keeping(kept, of: server), text: "Dataset filed.")
    }

    /// The seed's counts, name and digest (read from the file) and the
    /// maintenance receipt, with `topics` only when the call omitted it;
    /// `id_map` only when the call sent `return_id_map: true`.
    static func jsonImport(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        var data = importData(arguments: arguments, server: server)
        if arguments.objectValue?["return_id_map"] != .bool(true) { data["id_map"] = nil }
        return .init(data: .object(data),
                     text: "JSON seed import complete. " + AriaV2MaintenanceReply.text(server.objectValue?["maintenance"]))
    }

    /// The palace import's counts and its maintenance receipt, with `topics`
    /// only when the call omitted it.
    static func palaceImport(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        .init(data: .object(importData(arguments: arguments, server: server)),
              text: "Palace import complete. " + AriaV2MaintenanceReply.text(server.objectValue?["maintenance"]))
    }

    /// `server` without each key outside `kept`.
    static func keeping(_ kept: Set<String>, of server: JSONValue) -> JSONValue {
        .object((server.objectValue ?? [:]).filter { kept.contains($0.key) })
    }

    private static func importData(arguments: JSONValue, server: JSONValue) -> [String: JSONValue] {
        var data = server.objectValue ?? [:]
        if let maintenance = data["maintenance"] {
            data["maintenance"] = AriaV2MaintenanceReply.receipt(maintenance, arguments: arguments, echoes: ["topics"])
        }
        return data
    }
}
