// The fact quality level replies: the status compact text and the typed v2
// envelope for each result.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

extension AriaV2FactQualityLevel {
    /// When a level reaches a running server: the sentence each shown reply ends with.
    static let changeTakesEffect = "A level takes effect when the server next builds its fact extractor (at its start, or when fact extraction is turned on)."

    /// The status reply's compact text: the levels that are not the default (or `every kind
    /// at 90 (default)`), then when a change takes effect.
    static func text(_ levels: [KindLevel]) -> String {
        let named = levels.filter { $0.origin != "default" }
            .map { "\($0.kind) \($0.origin == "refused" ? "refused (fact extraction stays off until it is set)" : $0.level)" }
        let body: String
        if named.isEmpty {
            body = "Every fact kind is at \(FactQualityLevelSetting.defaultLevel) (default)."
        } else {
            body = "Every fact kind is at \(FactQualityLevelSetting.defaultLevel) (default) except: \(named.joined(separator: ", "))."
        }
        return body + " " + changeTakesEffect
    }

    /// The typed v2 envelope for `result` from `tool`: a status reply's data is
    /// `{"levels": [{kind, level, origin}, ...]}` in kind order, a set reply is
    /// `AriaV2SettingSetConfirmation.factQualityLevel`'s.
    public static func render(_ result: Result, tool: String, effect: AriaV2OperationEffect,
                              buildID: String, capabilityDigest: String) -> JSONValue {
        switch result {
        case .shown(let levels):
            let rows: [JSONValue] = levels.map {
                .object(["kind": .string($0.kind), "level": .string($0.level), "origin": .string($0.origin)])
            }
            return AriaV2Envelope.success(
                tool: tool, effect: effect,
                data: .object(["levels": .array(rows)]),
                meta: ["build_id": .string(buildID), "capability_digest": .string(capabilityDigest),
                       "completeness": .string("incomplete")],
                compactText: text(levels))
        case .saved(let row, let arguments):
            let server: JSONValue = .object(["kind": .string(row.kind), "level": .string(row.level), "origin": .string(row.origin)])
            return AriaV2SettingSetConfirmation.envelope(
                AriaV2SettingSetConfirmation.factQualityLevel(arguments: arguments, server: server),
                tool: tool, buildID: buildID, capabilityDigest: capabilityDigest)
        case .refusal(let refusal):
            return AriaV2Envelope.refusal(tool: tool, error: refusal)
        }
    }
}
