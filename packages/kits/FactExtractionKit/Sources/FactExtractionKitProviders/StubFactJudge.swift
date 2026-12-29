import CryptoKit
import FactExtractionKit
import Foundation
import ModelRuntimeKit

/// `stub-judge-v1`: a test-only judge that looks each candidate up in the
/// package's `stub_judge_table.json`. It lets the switch, the manifest and the
/// stage run end to end before a model judge exists.
///
/// Table: `{"default_confidence": c, "entries": [{"template": t, "fields":
/// {name: value}, "confidence": c}]}`. An entry is keyed by its template and
/// its non-empty fields as sorted `name=value` pairs, so a candidate's empty
/// fields never affect the lookup. A candidate with no entry gets
/// `default_confidence`. Confidences are not range-checked at load: one
/// outside [0, 1] fails the source at judge time as `inferenceFailed`, which
/// is how the shared vectors exercise that path.
public struct StubFactJudge: FactJudge {
    /// The table's filename in the package directory.
    public static let tableName = "stub_judge_table.json"
    private let defaultConfidence: Double
    private let confidences: [String: Double]

    private struct Table: Decodable {
        struct Entry: Decodable { let template: String; let fields: [String: String]; let confidence: Double }
        let default_confidence: Double
        let entries: [Entry]
    }

    /// A stub over the table bytes.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` when the table does not
    ///   decode or two entries share a key.
    public init(tableData: Data) throws {
        guard let table = try? JSONDecoder().decode(Table.self, from: tableData) else {
            throw FactExtractionError.invalidRequest("stub judge table is invalid")
        }
        var confidences: [String: Double] = [:]
        for entry in table.entries {
            let key = Self.key(template: entry.template, fields: entry.fields)
            guard confidences.updateValue(entry.confidence, forKey: key) == nil else {
                throw FactExtractionError.invalidRequest("stub judge table repeats an entry")
            }
        }
        self.defaultConfidence = table.default_confidence
        self.confidences = confidences
    }

    /// The lookup key: the template, then each non-empty field as
    /// `name=value` in name order, NUL-separated.
    static func key(template: String, fields: [String: String]) -> String {
        ([template] + fields.filter { !$0.value.isEmpty }.keys.sorted().map { $0 + "=" + fields[$0]! })
            .joined(separator: "\u{0}")
    }

    /// The table's confidence for the candidate; the span text is unused.
    public func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
        confidences[Self.key(template: candidate.template, fields: candidate.fields)] ?? defaultConfidence
    }

    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    public func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        .local(confidence: try await score(candidate, spanText: spanText))
    }
}
