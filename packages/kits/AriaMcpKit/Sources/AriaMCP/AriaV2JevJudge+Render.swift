import AriaMCPWire
import ServingLib

extension AriaV2JevJudge {
    /// The typed v2 envelope for `result` from `tool` (a set's: `AriaV2SettingSetConfirmation`).
    public static func render(_ result: Result, tool: String, effect: AriaV2OperationEffect,
                              buildID: String, capabilityDigest: String) -> JSONValue {
        switch result {
        case .shown(let state):
            let text = "Jev judge is \(state.judge) (\(state.origin)); \(state.keySet ? "a key is set" : "no key is set")."
                + " " + changeTakesEffect
            return AriaV2Envelope.success(
                tool: tool, effect: effect,
                data: .object(["judge": .string(state.judge), "origin": .string(state.origin), "key_set": .bool(state.keySet)]),
                meta: ["build_id": .string(buildID), "capability_digest": .string(capabilityDigest),
                       "completeness": .string("incomplete")],
                compactText: text)
        case .saved(let state, let arguments):
            let server: JSONValue = .object(["judge": .string(state.judge), "origin": .string(state.origin), "key_set": .bool(state.keySet)])
            return AriaV2SettingSetConfirmation.envelope(AriaV2SettingSetConfirmation.jevJudge(arguments: arguments, server: server),
                tool: tool, buildID: buildID, capabilityDigest: capabilityDigest)
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: tool, error: refusal)
        }
    }
}
