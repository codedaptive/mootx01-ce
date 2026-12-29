import Foundation
import FactExtractionKit
import FactExtractionKitProviders
import GeniusLocusKit

/// The estate preferences the fact chain reads: a snapshot of the served
/// estate's preferences table (`EstatePreferenceTable`), taken once the
/// estate is open. The stage switches `fact_extraction.judge` and
/// `fact_extraction.threshold_mode` and the Tiny's preferred unit
/// `fact_extraction.extractor_unit` are rows there, and so are the per-kind
/// quality levels (`fact_extraction.level.<kind>`); `config.json` keeps only
/// the device's package paths.
public struct FactChainPreferences: Sendable, Equatable, CustomStringConvertible, CustomDebugStringConvertible,
                                   CustomReflectable {
    /// The table's rows, by row.
    public let rows: [EstatePreferenceRow: String]
    /// The quality level rows set, kind → the stored text
    /// (`EstatePreferenceTable.qualityLevelRows`).
    public let levels: [String: String]

    /// A snapshot over `rows` and `levels`.
    public init(rows: [EstatePreferenceRow: String], levels: [String: String] = [:]) {
        self.rows = rows; self.levels = levels
    }

    /// No row set: every switch at its default.
    public static let unset = FactChainPreferences(rows: [:])

    /// The rows with the Jev key's value shown as `<redacted>`, in
    /// descriptions, `dump` and mirrors alike.
    private var redactedRows: [String: String] {
        Dictionary(uniqueKeysWithValues: rows.map { ($0.key.rawValue, $0.key == .jevJudgeKey ? "<redacted>" : $0.value) })
    }
    public var description: String {
        "FactChainPreferences(\(redactedRows.sorted { $0.key < $1.key }), levels: \(levels.sorted { $0.key < $1.key }))"
    }
    public var debugDescription: String { description }
    public var customMirror: Mirror { Mirror(self, children: ["rows": redactedRows, "levels": levels]) }

    /// The rows of `table` now.
    ///
    /// - Throws: the storage error.
    public static func read(from table: EstatePreferenceTable) async throws -> FactChainPreferences {
        FactChainPreferences(rows: try await table.values(), levels: try await table.qualityLevelRows())
    }

    /// The `fact_extraction.extractor_unit` row: the unit the Tiny extractor
    /// prefers, `gpu` (unset) or `neural_engine`. The compute ladder still
    /// applies, so a refused engine falls to the GPU, then the CPU.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("fact_extraction.extractor_unit must be gpu or neural_engine")`
    ///   when the row names anything else.
    public func extractorUnit() throws -> FactComputeUnit {
        switch rows[.factExtractorUnit] {
        case nil, "gpu": return .gpu
        case "neural_engine": return .neuralEngine
        default: throw FactExtractionError.invalidRequest("fact_extraction.extractor_unit must be gpu or neural_engine")
        }
    }

    /// The Jev judge's key when the `fact_judge_jev.switch` row is `on` and
    /// the `fact_judge_jev.key` row holds a key; nil otherwise, so nothing
    /// leaves the device by default (an unset switch is off).
    ///
    /// - Throws: when the switch row is neither `on` nor `off`.
    public func jevKey() throws -> JevKey? {
        switch rows[.jevJudgeSwitch] {
        case nil, "off": return nil
        case "on": return rows[.jevJudgeKey].flatMap(JevKey.init)
        default: throw FactExtractionError.invalidRequest("fact_judge_jev.switch must be on or off")
        }
    }

    /// The Jev key in force in `table`, read at each call: nil when the
    /// switch is off, unset or names nothing, when no key is set, or when the
    /// table cannot be read, so a failure to read keeps text on the device.
    /// The Jev judge reads it before each request.
    public static func liveJevKey(_ table: EstatePreferenceTable) -> @Sendable () async -> JevKey? {
        { (try? await read(from: table).jevKey()) ?? nil }
    }
}
