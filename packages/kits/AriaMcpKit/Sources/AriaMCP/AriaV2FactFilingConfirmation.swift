import AriaMCPWire
import ServingLib

/// The success replies of the fact writes: `moot_file_fact`, `moot_retire_fact` and
/// `moot_review_fact`.
///
/// Filing returns the minted `fact_id`, the record's `state`, and `event_time` only when the
/// caller sent none (the server then chose the filing time). Retire and review return `{}`:
/// the fact id and the decision are the caller's, so nothing in them is the server's.
enum AriaV2FactFilingConfirmation {
    /// `server`: the filed fact's `fact_id`, `state` and `event_time`.
    static func file(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let filed = server.objectValue ?? [:]
        var data: [String: JSONValue] = [:]
        if let factID = filed["fact_id"] { data["fact_id"] = factID }
        if let state = filed["state"] { data["state"] = state }
        if arguments.objectValue?["event_time"] == nil, let instant = filed["event_time"] {
            data["event_time"] = instant
        }
        return AriaV2WriteConfirmation(data: .object(data), text: "Filed fact.")
    }

    static func retire(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        AriaV2WriteConfirmation(data: .object([:]), text: "Retired fact.")
    }

    /// `server`: the applied `decision` (`accept` or `decline`).
    static func review(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let accepted = server.objectValue?["decision"]?.stringValue == "accept"
        return AriaV2WriteConfirmation(data: .object([:]), text: accepted ? "Accepted fact." : "Declined and retired fact.")
    }
}
