// AriaV2FactQualityLevel.swift — the per-fact-kind quality level as MCP tools.
//
// Shaped like the recall settings tools (`AriaV2RecallSettings`): a status and
// a set tool over the served estate's `fact_extraction.level.<kind>` rows
// (GeniusLocusKit `EstatePreferenceTable.qualityLevelRows` /
// `setQualityLevel`). A level is a Jev confidence level (95, 90, 85, 80 or
// 75); a kind with no row is at 90. The finder package's level map turns a
// kind's level into its accept rule (FactExtractionKit `FactLevelMap`).
//
// - `moot_fact_quality_level_status` takes no argument and reports every fact
//   kind with its level and origin (`setting`, `default`, or `refused` for a
//   stored value that names no level, which keeps fact extraction off until
//   it is set again). A pure read (effect `read`, the frozen read set).
// - `moot_fact_quality_level_set` takes `kind` and `level` (both required,
//   both strings from their enums), writes the row and reports the origin
//   read back, with the level in force only when it is not the one sent. A
//   mutation (ToolMutationInventory): a frozen serve refuses it.
//
// A level takes effect when the server next builds its fact extractor (its
// next start, or fact extraction turned off and on), as the other fact chain
// rows do.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import ServingLib

/// Typed core of the two fact quality level tools.
public enum AriaV2FactQualityLevel {
    /// Reports every fact kind's quality level.
    public static let statusToolName = "moot_fact_quality_level_status"
    /// Sets one fact kind's quality level.
    public static let setToolName = "moot_fact_quality_level_set"
    /// The levels as the tools write them, strictest first.
    static var levelValues: [String] { FactQualityLevelSetting.levels.map(String.init) }
    /// The fact kinds the tools name (`FactQualityLevelSetting.kinds`), for
    /// the catalog's schemas.
    static var kindValues: [String] { FactQualityLevelSetting.kinds }

    /// A status call: `{}` only, worded as the recall status tools word it.
    public struct StatusRequest: Sendable, Equatable {
        public init(arguments: [String: JSONValue]) throws {
            if let argument = arguments.keys.sorted().first {
                let message = "\(statusToolName) is inspection-only in ARIA v2 and accepts no arguments"
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: message,
                    data: .object([
                        "code": .string("invalid_argument"),
                        "path": .string(AriaV2InvalidArgument.jsonPathMember(argument)),
                        "message": .string(message),
                        "correction": .string("Call \(statusToolName) with an empty arguments object."),
                    ])
                )
            }
        }
    }

    /// A set call: `{kind, level}`, each required and checked against its
    /// values (`kind` first).
    public struct SetRequest: Sendable, Equatable {
        public let kind: String
        public let level: String
        /// The caller's object, for the reply's confirmation builder.
        let arguments: JSONValue

        public init(arguments: JSONValue) throws {
            let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["kind", "level"])
            let kind = try decoder.requireString("kind")
            let level = try decoder.requireString("level")
            if !FactQualityLevelSetting.kinds.contains(kind) {
                throw AriaV2InvalidArgument(path: "kind", message: "kind must be a fact kind",
                    allowed: FactQualityLevelSetting.kinds,
                    correction: "Pass one of the allowed kinds; \(statusToolName) lists every kind with its level.").jsonRPCError
            }
            if FactQualityLevelSetting.level(named: level) == nil {
                throw AriaV2InvalidArgument(path: "level", message: "level must be one of \(levelValues.joined(separator: ", "))",
                    allowed: levelValues,
                    correction: "Pass one of the allowed levels as a string; \(statusToolName) shows the current levels.").jsonRPCError
            }
            self.kind = kind; self.level = level; self.arguments = arguments
        }
    }

    /// One kind's level and where it came from.
    public struct KindLevel: Sendable, Equatable {
        public let kind: String
        /// The level in force for the next extractor build: the row when it
        /// names a level, else the default.
        public let level: String
        /// `setting`, `default`, or `refused` (the row names no level).
        public let origin: String
    }

    /// The result of a call: every kind (status), the one set with the set
    /// call's arguments, or an operational refusal.
    public enum Result: Sendable, Equatable {
        case shown([KindLevel])
        case saved(KindLevel, arguments: JSONValue)
        case refusal(AriaV2OperationalRefusal)
    }
}
