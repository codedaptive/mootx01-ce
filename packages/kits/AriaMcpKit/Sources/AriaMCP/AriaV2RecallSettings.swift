// AriaV2RecallSettings.swift — the two server recall settings as MCP tools.
//
// Each GeniusLocusKit `RecallSettings` value has a status and a set tool, on
// the monitoring pattern (`moot_monitoring_status` / `moot_monitoring_set`):
//
// - `moot_recall_effort_status` / `moot_recall_candidate_pick_status` take no
//   argument and report the value in force, plus what the served estate's
//   preferences table holds when that differs. They are pure reads (effect `read`, the frozen read
//   set), so a frozen serve answers them.
// - `moot_recall_effort_set` / `moot_recall_candidate_pick_set` take one
//   required argument, write it to the estate's preferences table and the
//   running kit (`GeniusLocusKit.setRecallEffort` / `setCandidatePick`), then
//   report the origin read back from the table, not the value the call sent.
//   They are mutations (ToolMutationInventory):
//   a frozen serve refuses them, so a frozen benchmark serve takes the setting
//   from `mootx01 recall-effort` / `mootx01 candidate-pick` before it starts.
//
// The settings are server-wide: every recall's cross-encoder stage reads them,
// and no recall tool argument carries them. A value outside the set is an
// invalid argument (the allowed values listed); a kit with no installed
// estate, or a write the table refused, is an operational refusal, never a
// reported success.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

/// Typed core of the four recall setting tools.
public enum AriaV2RecallSettings {
    /// Reports the recall effort level in force.
    public static let effortStatusToolName = "moot_recall_effort_status"
    /// Sets the recall effort level.
    public static let effortSetToolName = "moot_recall_effort_set"
    /// Reports the cross-encoder candidate pick in force.
    public static let candidatePickStatusToolName = "moot_recall_candidate_pick_status"
    /// Sets the cross-encoder candidate pick.
    public static let candidatePickSetToolName = "moot_recall_candidate_pick_set"
    /// The effort set tool's one argument.
    static let effortKey = "effort"
    /// The candidate pick set tool's one argument.
    static let candidatePickKey = "candidate_pick"

    /// Report the request's setting on `kit`. Reads only: the kit's settings
    /// and the estate's preferences table.
    public static func execute(_ request: StatusRequest, kit: GeniusLocusKit) async -> Result {
        await report(request.setting, settings: await kit.recallSettings, kit: kit)
    }

    /// Set the request's setting on `kit` and the estate's preferences table,
    /// then report it read back. The row's `updated_at` is the call's time.
    public static func execute(_ request: SetRequest, kit: GeniusLocusKit) async -> Result {
        let settings: RecallSettings
        do {
            switch request.setting {
            case .effort: settings = try await kit.setRecallEffort(try RecallSettings.effort(named: request.value), now: Date())
            case .candidatePick: settings = try await kit.setCandidatePick(try RecallSettings.candidatePick(named: request.value), now: Date())
            }
        } catch RecallSettingsError.notPersisted {
            return .refusal(AriaV2OperationalRefusal(
                code: "recall_settings_unavailable",
                message: "This server has no estate preferences table, so the recall setting cannot be persisted.",
                retryable: false))
        } catch {
            return .refusal(AriaV2OperationalRefusal(
                code: "recall_settings_unwritten",
                message: "The recall setting was not saved: \(error).",
                retryable: false,
                recovery: .object(["tool": .string(request.setting.statusToolName), "arguments": .object([:])])))
        }
        return await report(request.setting, settings: settings, kit: kit)
    }

    /// The value in force in `settings`, its origin, and what the table holds
    /// now, reported only when it differs from the value in force.
    private static func report(_ setting: Setting, settings: RecallSettings, kit: GeniusLocusKit) async -> Result {
        let persistedValue: String?
        do {
            persistedValue = try await kit.persistedRecallSettings().map { value(of: setting, in: $0) }
        } catch {
            persistedValue = "refused"
        }
        let inForce = value(of: setting, in: settings)
        let origin: String
        switch setting {
        case .effort: origin = settings.effort == nil ? "default" : "setting"
        case .candidatePick: origin = settings.candidatePick == nil ? "default" : "setting"
        }
        return .shown(value: inForce, origin: origin, persisted: persistedValue == inForce ? nil : persistedValue)
    }

    private static func value(of setting: Setting, in settings: RecallSettings) -> String {
        setting == .effort ? settings.effectiveEffort.rawValue : settings.effectivePick.rawValue
    }

    /// The typed v2 envelope for `result` from `tool`: effect `read` for a
    /// status tool, `write` for a set tool, whose reply is
    /// `AriaV2SettingSetConfirmation`'s.
    public static func render(
        _ result: Result, setting: Setting, tool: String, effect: AriaV2OperationEffect,
        buildID: String, capabilityDigest: String
    ) -> JSONValue {
        switch result {
        case .shown(let value, let origin, let persisted) where effect == .write:
            // The set call's one argument is the value now in force.
            var server: [String: JSONValue] = [setting.key: .string(value), "origin": .string(origin)]
            server["persisted"] = persisted.map(JSONValue.string)
            let arguments: JSONValue = .object([setting.key: .string(value)])
            let confirmation = setting == .effort
                ? AriaV2SettingSetConfirmation.effort(arguments: arguments, server: .object(server))
                : AriaV2SettingSetConfirmation.candidatePick(arguments: arguments, server: .object(server))
            return AriaV2SettingSetConfirmation.envelope(confirmation, tool: tool, buildID: buildID, capabilityDigest: capabilityDigest)
        case .shown(let value, let origin, let persisted):
            let label = setting == .effort ? "Recall effort" : "Candidate pick"
            var data: [String: JSONValue] = [setting.key: .string(value), "origin": .string(origin)]
            var text = "\(label) is \(value) (\(origin))."
            if let persisted {
                data["persisted"] = .string(persisted)
                text += persisted == "refused"
                    ? " The estate preferences are refused; this server keeps the value above."
                    : " The estate preferences hold \(persisted), which this server takes at its next start."
            }
            return AriaV2Envelope.success(
                tool: tool,
                effect: effect,
                data: .object(data),
                meta: [
                    "build_id": .string(buildID),
                    "capability_digest": .string(capabilityDigest),
                    "completeness": .string("incomplete"),
                ],
                compactText: text)
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: tool, error: refusal)
        }
    }
}
