// The fact quality level tools run against the served estate: read the
// level of every kind, or set one kind and read it back.

import AriaMCPWire
import Foundation
import GeniusLocusKit

extension AriaV2FactQualityLevel {
    /// Every kind's level and origin over `rows` (kind → stored text).
    static func levels(_ rows: [String: String], kinds: [String] = FactQualityLevelSetting.kinds) -> [KindLevel] {
        kinds.map { kind in
            guard let text = rows[kind] else {
                return KindLevel(kind: kind, level: String(FactQualityLevelSetting.defaultLevel), origin: "default")
            }
            return FactQualityLevelSetting.level(named: text) != nil
                ? KindLevel(kind: kind, level: text, origin: "setting")
                : KindLevel(kind: kind, level: String(FactQualityLevelSetting.defaultLevel), origin: "refused")
        }
    }

    /// Report every kind of the estate `handle` names on `kit`. Reads only.
    public static func execute(_ request: StatusRequest, kit: GeniusLocusKit, handle: EstateHandle) async -> Result {
        do {
            return .shown(levels(try await kit.preferenceTable(for: handle).qualityLevelRows()))
        } catch {
            return .refusal(AriaV2OperationalRefusal(code: "fact_quality_level_unavailable",
                message: "The estate preferences could not be read.", retryable: true))
        }
    }

    /// Set the request's kind on the estate `handle` names on `kit`, then
    /// report it read back. The row's `updated_at` is the call's time.
    public static func execute(_ request: SetRequest, kit: GeniusLocusKit, handle: EstateHandle) async -> Result {
        do {
            let table = try await kit.preferenceTable(for: handle)
            try await table.setQualityLevel(kind: request.kind, level: request.level, now: Date())
            let rows = try await table.qualityLevelRows()
            return .saved(levels(rows, kinds: [request.kind])[0], arguments: request.arguments)
        } catch {
            return .refusal(AriaV2OperationalRefusal(code: "fact_quality_level_unwritten",
                message: "The fact quality level was not saved: the estate preferences could not be written.",
                retryable: false, recovery: .object(["tool": .string(statusToolName), "arguments": .object([:])])))
        }
    }
}
