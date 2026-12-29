// DeltaFeatureSharedVectorTests.swift
//
// Conformance test for DeltaFeatureExtractor against the shared vector table
// Tests/SharedVectors/delta_feature_shared_vectors.tsv (SUBSTRATEML_SPEC § 5.24.2).
//
// Every row goes through the public entry points DeltaFeatureExtractor.analyzeNumerical
// and DeltaFeatureExtractor.analyzeCategorical. The table has three row kinds:
//   num  - a numerical trajectory: deltaType, terminalValue, convergenceScore,
//          confidence, slope.
//   cat  - a categorical trajectory: deltaType, terminalValue, convergenceScore,
//          confidence.
//   term - the terminalValue string of a one-observation numerical sequence. This pins
//          the Double.description form: decimal for 1e-4 <= |x| <= 2^53 (2^53 inclusive),
//          exponent form above 2^53 or below 1e-4, nan, inf, -inf, and -0.0 (decimal).
//          An exact tie between two shortest candidates takes the even last digit.
// The Rust port reads the same table, and both ports must agree exactly.
//
// The table's inputs and expected values are fixed. A failing row means the algorithm
// disagrees with the table. The vector is never edited to make the row pass.
//
// Parsing rules (the table's own header states the same rules):
//   - Fields are separated by '|'. Lines beginning with '#' and blank lines are skipped.
//   - An empty values field is the empty sequence: never [""], never a 0.0 element.
//   - Observation i carries Date(timeIntervalSince1970: Double(i)). Classification reads
//     only the values; the timestamps exist to satisfy the (value, timestamp) shape.
//   - A slope of '-' means nil. Any other slope is compared with exact Float32 equality.
//   - convergenceScore and confidence are compared within 1e-6 of their Float32 value.
//   - terminalValue is compared byte for byte.
//   - An unknown row kind, a wrong field count, or an unparseable field is a table error.
//     The tableParsesCleanly test fails on any table error, naming the row id.

import Foundation
import SubstrateML
import Testing

// MARK: - Parsed rows

/// One `num` row: a numerical sequence and its expected classification.
/// `slope` is nil where the table holds '-'.
struct SharedDeltaNumericalRow: Sendable {
    let id: String
    let values: [Double]
    let decayLambda: Float32
    let deltaType: String
    let terminalValue: String
    let convergenceScore: Float32
    let confidence: Float32
    let slope: Float32?
}

/// One `cat` row: a categorical sequence and its expected classification.
struct SharedDeltaCategoricalRow: Sendable {
    let id: String
    let values: [String]
    let decayLambda: Float32
    let deltaType: String
    let terminalValue: String
    let convergenceScore: Float32
    let confidence: Float32
}

/// One `term` row: a single numerical observation and the expected terminalValue string.
struct SharedDeltaTerminalRow: Sendable {
    let id: String
    let value: Double
    let terminalValue: String
}

/// Every parsed row of the table, plus the problems found while parsing it.
/// Parse problems are collected rather than thrown, so the parametric tests can be
/// declared at file scope. The tableParsesCleanly test fails on any entry in `errors`.
struct SharedDeltaTable: Sendable {
    let numerical: [SharedDeltaNumericalRow]
    let categorical: [SharedDeltaCategoricalRow]
    let terminal: [SharedDeltaTerminalRow]
    let errors: [String]
}

/// Table problems. Each case names the row id, so the failure identifies the row.
enum SharedVectorParseError: Error, CustomStringConvertible {
    case unreadable(file: String, reason: String)
    case unknownKind(id: String, kind: String)
    case fieldCount(id: String, kind: String, found: Int, expected: Int)
    case badField(id: String, field: String, text: String)

    var description: String {
        switch self {
        case let .unreadable(file, reason):
            return "table \(file) is unreadable: \(reason)"
        case let .unknownKind(id, kind):
            return "row \(id): unknown row kind '\(kind)'"
        case let .fieldCount(id, kind, found, expected):
            return "row \(id): \(kind) row has \(found) fields, expected \(expected)"
        case let .badField(id, field, text):
            return "row \(id): field \(field) '\(text)' does not parse"
        }
    }
}

extension SharedDeltaNumericalRow: CustomTestStringConvertible {
    var testDescription: String { id }
}

extension SharedDeltaCategoricalRow: CustomTestStringConvertible {
    var testDescription: String { id }
}

extension SharedDeltaTerminalRow: CustomTestStringConvertible {
    var testDescription: String { id }
}

// MARK: - Loading and parsing

extension SharedDeltaTable {
    /// Reads the shared TSV from the SharedVectors folder beside this file's directory.
    static func load() -> SharedDeltaTable {
        let name = "delta_feature_shared_vectors.tsv"
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("SharedVectors/\(name)")
        do {
            return parse(try String(contentsOf: url, encoding: .utf8))
        } catch {
            let problem = SharedVectorParseError.unreadable(file: name, reason: "\(error)")
            return SharedDeltaTable(numerical: [], categorical: [], terminal: [],
                                    errors: [problem.description])
        }
    }

    /// Parses the table text. A row that fails to parse is recorded in `errors` and skipped;
    /// the remaining rows are still returned, so every other row is still tested.
    static func parse(_ text: String) -> SharedDeltaTable {
        var numerical: [SharedDeltaNumericalRow] = []
        var categorical: [SharedDeltaCategoricalRow] = []
        var terminal: [SharedDeltaTerminalRow] = []
        var errors: [String] = []

        for line in text.split(whereSeparator: \.isNewline) {
            let raw = String(line)
            if raw.trimmingCharacters(in: .whitespaces).isEmpty || raw.hasPrefix("#") { continue }
            // omittingEmptySubsequences is false: an empty field is a real, empty value.
            let fields = raw.split(separator: "|", omittingEmptySubsequences: false).map(String.init)
            let id = fields.count > 1 ? fields[1] : "<no id>"
            do {
                switch fields[0] {
                case "num": numerical.append(try parseNumerical(fields, id: id))
                case "cat": categorical.append(try parseCategorical(fields, id: id))
                case "term": terminal.append(try parseTerminal(fields, id: id))
                default: throw SharedVectorParseError.unknownKind(id: id, kind: fields[0])
                }
            } catch {
                errors.append("\(error)")
            }
        }
        return SharedDeltaTable(numerical: numerical, categorical: categorical,
                                terminal: terminal, errors: errors)
    }

    // num|id|values|decayLambda|deltaType|terminalValue|convergenceScore|confidence|slope
    private static func parseNumerical(_ f: [String], id: String) throws -> SharedDeltaNumericalRow {
        try requireFieldCount(f, 9, id: id)
        // '-' is the table's spelling of nil. Any other slope must parse as a Float32.
        let slope: Float32?
        if f[8] == "-" {
            slope = nil
        } else {
            let parsed: Float32 = try parseField(f[8], "slope", id: id)
            slope = parsed
        }
        return SharedDeltaNumericalRow(
            id: id,
            values: try parseDoubles(f[2], id: id),
            decayLambda: try parseField(f[3], "decayLambda", id: id),
            deltaType: f[4],
            terminalValue: f[5],
            convergenceScore: try parseField(f[6], "convergenceScore", id: id),
            confidence: try parseField(f[7], "confidence", id: id),
            slope: slope)
    }

    // cat|id|values|decayLambda|deltaType|terminalValue|convergenceScore|confidence
    private static func parseCategorical(_ f: [String], id: String) throws -> SharedDeltaCategoricalRow {
        try requireFieldCount(f, 8, id: id)
        return SharedDeltaCategoricalRow(
            id: id,
            values: f[2].isEmpty ? [] : f[2].split(separator: ",", omittingEmptySubsequences: false).map(String.init),
            decayLambda: try parseField(f[3], "decayLambda", id: id),
            deltaType: f[4],
            terminalValue: f[5],
            convergenceScore: try parseField(f[6], "convergenceScore", id: id),
            confidence: try parseField(f[7], "confidence", id: id))
    }

    // term|id|value|terminalValue
    private static func parseTerminal(_ f: [String], id: String) throws -> SharedDeltaTerminalRow {
        try requireFieldCount(f, 4, id: id)
        return SharedDeltaTerminalRow(
            id: id,
            value: try parseField(f[2], "value", id: id),
            terminalValue: f[3])
    }

    /// The empty field is the empty sequence. A non-empty field is split on ',' with empty
    /// pieces kept, so "1,,2" is a table error rather than silently becoming [1, 2].
    private static func parseDoubles(_ field: String, id: String) throws -> [Double] {
        if field.isEmpty { return [] }
        return try field.split(separator: ",", omittingEmptySubsequences: false).map { part -> Double in
            try parseField(String(part), "values", id: id)
        }
    }

    /// Parses one field with the type's own LosslessStringConvertible initialiser.
    /// Double(String) accepts nan, inf, -inf and -0.0, which the term rows need.
    /// Float32(String) parses directly to the nearest Float32, the same value the table's
    /// Float32 comparisons name; it is not routed through Double.
    private static func parseField<T: LosslessStringConvertible>(
        _ text: String, _ field: String, id: String
    ) throws -> T {
        guard let parsed = T(text) else {
            throw SharedVectorParseError.badField(id: id, field: field, text: text)
        }
        return parsed
    }

    private static func requireFieldCount(_ f: [String], _ expected: Int, id: String) throws {
        guard f.count == expected else {
            throw SharedVectorParseError.fieldCount(id: id, kind: f[0], found: f.count, expected: expected)
        }
    }
}

/// Byte-for-byte equality, the comparison the table's terminalValue column asks for.
/// String == applies Unicode canonical equivalence, which is looser than the table's contract.
private func sameBytes(_ actual: String, _ expected: String) -> Bool {
    actual.utf8.elementsEqual(expected.utf8)
}

/// The table, parsed once per test process. Parametric tests read it when the suite is
/// declared, so it lives at file scope; the initialiser runs lazily on first use.
private let deltaFeatureSharedTable = SharedDeltaTable.load()

// MARK: - Tests

@Suite("DeltaFeatureExtractor shared vector table (SUBSTRATEML_SPEC § 5.24.2)")
struct DeltaFeatureSharedVectorTests {

    /// Guards against an empty or partly unreadable table. Without it, a missing file would
    /// produce zero parametric cases and the suite would pass without running a single row.
    @Test("table parses with no errors and holds at least one row of each kind")
    func tableParsesCleanly() {
        let table = deltaFeatureSharedTable
        #expect(table.errors.isEmpty,
                "table has parse errors: \(table.errors.joined(separator: "; "))")
        #expect(table.numerical.count > 0, "no num rows parsed")
        #expect(table.categorical.count > 0, "no cat rows parsed")
        #expect(table.terminal.count > 0, "no term rows parsed")
    }

    @Test("numerical row", arguments: deltaFeatureSharedTable.numerical)
    func numericalRow(_ row: SharedDeltaNumericalRow) {
        let sequence: [(value: Double, timestamp: Date)] = row.values.enumerated().map {
            (value: $0.element, timestamp: Date(timeIntervalSince1970: Double($0.offset)))
        }
        let actual = DeltaFeatureExtractor.analyzeNumerical(sequence: sequence,
                                                            decayLambda: row.decayLambda)
        #expect(actual.deltaType.rawValue == row.deltaType,
                "row \(row.id): deltaType expected \(row.deltaType), got \(actual.deltaType.rawValue)")
        #expect(sameBytes(actual.terminalValue, row.terminalValue),
                "row \(row.id): terminalValue expected \(row.terminalValue), got \(actual.terminalValue)")
        #expect(abs(actual.convergenceScore - row.convergenceScore) <= 1e-6,
                "row \(row.id): convergenceScore expected \(row.convergenceScore), got \(actual.convergenceScore)")
        #expect(abs(actual.confidence - row.confidence) <= 1e-6,
                "row \(row.id): confidence expected \(row.confidence), got \(actual.confidence)")
        #expect(actual.slope == row.slope,
                "row \(row.id): slope expected \(String(describing: row.slope)), got \(String(describing: actual.slope))")
    }

    @Test("categorical row", arguments: deltaFeatureSharedTable.categorical)
    func categoricalRow(_ row: SharedDeltaCategoricalRow) {
        let sequence: [(value: String, timestamp: Date)] = row.values.enumerated().map {
            (value: $0.element, timestamp: Date(timeIntervalSince1970: Double($0.offset)))
        }
        let actual = DeltaFeatureExtractor.analyzeCategorical(sequence: sequence,
                                                              decayLambda: row.decayLambda)
        #expect(actual.deltaType.rawValue == row.deltaType,
                "row \(row.id): deltaType expected \(row.deltaType), got \(actual.deltaType.rawValue)")
        #expect(sameBytes(actual.terminalValue, row.terminalValue),
                "row \(row.id): terminalValue expected \(row.terminalValue), got \(actual.terminalValue)")
        #expect(abs(actual.convergenceScore - row.convergenceScore) <= 1e-6,
                "row \(row.id): convergenceScore expected \(row.convergenceScore), got \(actual.convergenceScore)")
        #expect(abs(actual.confidence - row.confidence) <= 1e-6,
                "row \(row.id): confidence expected \(row.confidence), got \(actual.confidence)")
    }

    @Test("terminal row", arguments: deltaFeatureSharedTable.terminal)
    func terminalRow(_ row: SharedDeltaTerminalRow) {
        let sequence: [(value: Double, timestamp: Date)] = [
            (value: row.value, timestamp: Date(timeIntervalSince1970: 0))
        ]
        let actual = DeltaFeatureExtractor.analyzeNumerical(sequence: sequence, decayLambda: 0.8)
        #expect(sameBytes(actual.terminalValue, row.terminalValue),
                "row \(row.id): terminalValue expected \(row.terminalValue), got \(actual.terminalValue)")
    }
}
