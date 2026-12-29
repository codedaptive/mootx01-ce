import AriaMCPWire
import ServingLib

extension AriaV2DataMobilityConfirmation {
    /// The minted job id, its status, and the export scope only when the call
    /// omitted it (the server's default). The kind is the tool's and the vault
    /// path is the call's.
    static func vaultExport(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        var kept: Set<String> = ["job_id", "status"]
        if arguments.objectValue?["scope"] == nil { kept.insert("scope") }
        return .init(data: keeping(kept, of: server), text: launchText("export", server: server))
    }

    /// The minted job id, its status and the vault's note count.
    static func vaultImport(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        .init(data: keeping(["job_id", "status", "note_count"], of: server), text: launchText("import", server: server))
    }

    /// The vault and estate lists and counts the server read, and the import
    /// report when it applied; `applied` repeats the call's `apply` and goes.
    static func vaultReconcile(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        .init(data: .object((server.objectValue ?? [:]).filter { $0.key != "applied" }),
              text: "Vault reconciliation complete.")
    }

    private static func launchText(_ kind: String, server: JSONValue) -> String {
        "Vault \(kind) job \(server.objectValue?["job_id"]?.stringValue ?? "") is running."
    }
}
