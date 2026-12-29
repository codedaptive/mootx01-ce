import Foundation
import Testing
@testable import MootInstallerCore

@Suite("HarnessMemoryEnableGate")
struct HarnessMemoryEnableGateTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let malformed: Bool
        let yes: Bool
        let answer: String?
        let expected: HarnessMemoryEnableGate.Decision?
        let written: String
        var testDescription: String { name }
    }

    static let summary = "SUMMARY\n"
    static let question = "Proceed? [y/N] "
    static let cancelled = "Cancelled \u{2014} no changes made.\n"

    static let rows: [Row] = [
        Row(name: "settings not JSON", malformed: true, yes: false, answer: "y", expected: nil, written: ""),
        Row(name: "answer n", malformed: false, yes: false, answer: "n", expected: .cancelled,
            written: summary + question + cancelled),
        Row(name: "answer y", malformed: false, yes: false, answer: "y", expected: .proceed,
            written: summary + question),
        Row(name: "--yes", malformed: false, yes: true, answer: "n", expected: .proceed, written: summary),
    ]

    @Test("decide", arguments: rows)
    func decide(row: Row) throws {
        var written = ""
        let readSettings: () throws -> [String: Any] = {
            if row.malformed { throw HarnessMemorySettingsParseError(detail: "bad") }
            return [:]
        }
        let run = {
            try HarnessMemoryEnableGate.decide(
                readSettings: readSettings, summary: Self.summary, yes: row.yes,
                readLine: { row.answer }, write: { written += $0 }
            )
        }
        if let expected = row.expected {
            #expect(try run() == expected)
        } else {
            #expect(throws: HarnessMemorySettingsParseError.self) { try run() }
        }
        #expect(written == row.written)
    }
}
