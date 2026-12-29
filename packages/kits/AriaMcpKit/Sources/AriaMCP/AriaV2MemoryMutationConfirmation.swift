import AriaMCPWire
import ServingLib

/// The success replies of the memory mutations: update, withdraw, erase, confirm, move, link
/// and review_tunnel (R-370).
///
/// The ids these calls name are the caller's, so no reply data or text carries them. What
/// stays is what the server minted or decided: the erase outcome and refused siblings, a new
/// tunnel id, a defaulted lifecycle, and the endorsement and contest state of a review.
enum AriaV2MemoryMutationConfirmation {
    static func update(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: .object([:]), text: "Updated memory.")
    }

    static func withdraw(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: .object([:]), text: "Withdrew memory.")
    }

    static func confirm(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: .object([:]), text: "Confirmed memory.")
    }

    /// Move returns `{}` on every lane: the placement is the caller's, or on the first-party
    /// lane the memory's current wing, which the server keeps rather than chooses.
    static func move(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: .object([:]), text: "Moved memory.")
    }

    /// `server`: `outcome` (`tombstoned`, `tombstoned_partially`, `nothing_tombstoned`),
    /// `refused_sibling_memory_ids`, and the counts `skipped` (above the caller's unlock),
    /// `not_exportable` and `tombstoned`, each 0 when absent. The counts also ride in meta.
    static func erase(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let outcome = server.objectValue ?? [:]
        let verdict = outcome["outcome"]?.stringValue ?? ""
        let refusedIDs = outcome["refused_sibling_memory_ids"] ?? .array([])
        let count = { (key: String) in Int(outcome[key]?.integerValue ?? 0) }
        return AriaV2WriteConfirmation(
            data: .object(["outcome": .string(verdict), "refused_sibling_memory_ids": refusedIDs]),
            text: eraseText(outcome: verdict, refused: refusedIDs.arrayValue?.count ?? 0,
                            skipped: count("skipped"), notExportable: count("not_exportable")))
    }

    /// The prose of a tombstone reply, pinned by the shared write-confirmation vectors. The head follows the outcome;
    /// a record above the caller's unlock, or not public to an exportable-only caller, is
    /// counted, never named (LOCUSKIT_SPEC § B-8c). "Tombstoned": the record is kept as a
    /// tombstone with its content zeroed.
    static func eraseText(outcome: String, refused: Int, skipped: Int, notExportable: Int) -> String {
        switch outcome {
        case "tombstoned": return "Tombstoned memory."
        case "nothing_tombstoned": return clauses(head: "Tombstoned nothing for memory", refused, skipped, notExportable)
        default: return clauses(head: "Partially tombstoned memory", refused, skipped, notExportable)
        }
    }

    private static func clauses(head: String, _ refused: Int, _ skipped: Int, _ notExportable: Int) -> String {
        var parts = [head]
        if refused > 0 {
            parts.append("\(refused) sibling(s) kept: ever accepted, an id that is not a UUID, or refused by the audit gate")
        }
        if skipped > 0 { parts.append("\(skipped) record(s) above the caller's unlock skipped") }
        if notExportable > 0 { parts.append("\(notExportable) record(s) that are not public skipped") }
        return parts.joined(separator: "; ") + "."
    }

    /// `server`: the minted `tunnel_id` and its `lifecycle`. The lifecycle comes back only when
    /// the caller omitted `proposed` (the server then filed the edge active); the text follows it.
    static func link(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let filed = server.objectValue ?? [:]
        let tunnelID = filed["tunnel_id"]?.stringValue ?? ""
        var data: [String: JSONValue] = ["tunnel_id": .string(tunnelID)]
        if arguments.objectValue?["proposed"] == nil, let lifecycle = filed["lifecycle"] { data["lifecycle"] = lifecycle }
        let text = filed["lifecycle"]?.stringValue == "proposed"
            ? "Proposed tunnel \(tunnelID); review it with moot_review_tunnel."
            : "Linked memories with tunnel \(tunnelID)."
        return AriaV2WriteConfirmation(data: .object(data), text: text)
    }

    /// `server`: an endorsement's `new_endorser`, `distinct_endorsers` and `contested`; or an
    /// agent objection's `withdrawn` and `contested`; `reviewer` (`user` or `agent`) says whose
    /// verdict it was. A user verdict returns `{}`: its result follows from the decision sent.
    static func review(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let outcome = server.objectValue ?? [:]
        let pick = { (keys: [String]) in JSONValue.object(outcome.filter { keys.contains($0.key) }) }
        if arguments.objectValue?["decision"]?.stringValue == "endorse" {
            return AriaV2WriteConfirmation(data: pick(["new_endorser", "distinct_endorsers", "contested"]), text: "Endorsed tunnel.")
        }
        if outcome["reviewer"]?.stringValue == "user" {
            return AriaV2WriteConfirmation(data: .object([:]), text: "Reviewed tunnel.")
        }
        return AriaV2WriteConfirmation(data: pick(["withdrawn", "contested"]), text: "Recorded an objection to the tunnel.")
    }
}
