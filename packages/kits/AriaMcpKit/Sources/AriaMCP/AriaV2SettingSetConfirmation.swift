import AriaMCPWire
import ServingLib

/// The success replies of the five setting writes (`moot_fact_quality_level_set`,
/// `moot_jev_judge_set`, `moot_monitoring_set`, `moot_recall_candidate_pick_set`,
/// `moot_recall_effort_set`), under R-370: a reply names the origin the server
/// reports and only the state the call did not set itself. The status tools keep
/// their own renderers.
///
/// `arguments` is the caller's object (an absent key was omitted); `server` is the
/// setting read back after the write, with the keys the status reply uses.
enum AriaV2SettingSetConfirmation {
    /// `{origin}`, plus the `level` in force when the server reports another origin
    /// than `setting` (the sent level is then not the one in force).
    static func factQualityLevel(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let origin = string(server, "origin")
        var data: [String: JSONValue] = ["origin": .string(origin)]
        var text = "Fact quality level saved (\(origin))."
        if origin != "setting" {
            let level = string(server, "level")
            data["level"] = .string(level)
            text += " Level in force: \(level)."
        }
        return .init(data: .object(data), text: text + " " + AriaV2FactQualityLevel.changeTakesEffect)
    }

    /// `{origin}`, plus `judge` when the call sent no `judge` and `key_set` when it
    /// sent no `clear_key`: the call set the other.
    static func jevJudge(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        let sent = arguments.objectValue ?? [:]
        let origin = string(server, "origin")
        var data: [String: JSONValue] = ["origin": .string(origin)]
        var text = "Jev judge saved (\(origin))."
        if sent["judge"] == nil {
            let judge = string(server, "judge")
            data["judge"] = .string(judge)
            text += " Jev judge is \(judge)."
        }
        if sent["clear_key"] == nil, let keySet = server.objectValue?["key_set"]?.boolValue {
            data["key_set"] = .bool(keySet)
            text += keySet ? " A key is set." : " No key is set."
        }
        return .init(data: .object(data), text: text + " " + AriaV2JevJudge.changeTakesEffect)
    }

    /// `{}`: the state read back always equals the `enabled` the call sent.
    static func monitoring(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        .init(data: .object([:]), text: "Monitoring saved.")
    }

    /// `{origin, persisted?}`: the pick read back equals the one sent.
    static func candidatePick(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        recallSetting("Candidate pick", server: server)
    }

    /// `{origin, persisted?}`: the effort read back equals the one sent.
    static func effort(arguments: JSONValue, server: JSONValue) -> AriaV2WriteConfirmation {
        recallSetting("Recall effort", server: server)
    }

    /// The setting writes' envelope: effect `write` and the meta the status
    /// replies carry.
    static func envelope(_ confirmation: AriaV2WriteConfirmation, tool: String,
                         buildID: String, capabilityDigest: String) -> JSONValue {
        AriaV2Envelope.success(
            tool: tool, effect: .write, data: confirmation.data,
            meta: ["build_id": .string(buildID), "capability_digest": .string(capabilityDigest),
                   "completeness": .string("incomplete")],
            compactText: confirmation.text)
    }

    /// A recall setting's reply: its origin, and what the estate's preferences
    /// table holds when that differs from the value in force (`refused` for a
    /// refused row).
    private static func recallSetting(_ label: String, server: JSONValue) -> AriaV2WriteConfirmation {
        let origin = string(server, "origin")
        var data: [String: JSONValue] = ["origin": .string(origin)]
        var text = "\(label) saved (\(origin))."
        if let persisted = server.objectValue?["persisted"]?.stringValue {
            data["persisted"] = .string(persisted)
            text += persisted == "refused"
                ? " The estate preferences are refused; this server keeps the value above."
                : " The estate preferences hold \(persisted), which this server takes at its next start."
        }
        return .init(data: .object(data), text: text)
    }

    private static func string(_ server: JSONValue, _ key: String) -> String {
        server.objectValue?[key]?.stringValue ?? ""
    }
}
