import Foundation
import Testing
@testable import MootInstallerCore

@Suite("HarnessMemoryDisableGate")
struct HarnessMemoryDisableGateTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let name: String
        let enabled: Bool
        let yes: Bool
        let answer: String?
        let expected: HarnessMemoryDisableGate.Decision
        let written: String
        let asked: Bool
        var testDescription: String { name }
    }

    static let home = URL(fileURLWithPath: "/Users/gate-test")
    static let question = "Disable Harness Memory Mode and restore auto-memory? [y/N] "
    static let cancelled = "Cancelled \u{2014} no changes made.\n"

    static let rows: [Row] = [
        Row(name: "not enabled", enabled: false, yes: false, answer: "y", expected: .notEnabled,
            written: "Harness Memory Mode is not currently enabled \u{2014} nothing to disable.\n", asked: false),
        Row(name: "enabled, --yes", enabled: true, yes: true, answer: "n", expected: .proceed,
            written: "", asked: false),
        Row(name: "answer y", enabled: true, yes: false, answer: "y\n", expected: .proceed,
            written: question, asked: true),
        Row(name: "answer YES", enabled: true, yes: false, answer: "YES", expected: .proceed,
            written: question, asked: true),
        Row(name: "answer n", enabled: true, yes: false, answer: "n", expected: .cancelled,
            written: question + cancelled, asked: true),
        Row(name: "empty answer", enabled: true, yes: false, answer: "", expected: .cancelled,
            written: question + cancelled, asked: true),
        Row(name: "EOF", enabled: true, yes: false, answer: nil, expected: .cancelled,
            written: question + cancelled, asked: true),
    ]

    @Test("decide", arguments: rows)
    func decide(row: Row) throws {
        let settings: [String: Any] = row.enabled
            ? HarnessMemorySettings.addHookEntry(
                to: [:], commandPath: HarnessMemorySettings.hookCommandPath(homeDirectory: Self.home))
            : [:]

        var written = ""
        var asked = false
        let decision = try HarnessMemoryDisableGate.decide(
            readSettings: { settings }, homeDirectory: Self.home, yes: row.yes,
            readLine: { asked = true; return row.answer },
            write: { written += $0 }
        )

        #expect(decision == row.expected)
        #expect(written == row.written)
        #expect(asked == row.asked)
    }

    @Test("settings read error is rethrown")
    func readErrorRethrown() {
        let failure = HarnessMemorySettingsParseError(detail: "truncated object")
        var written = ""
        var asked = false
        #expect(throws: failure) {
            try HarnessMemoryDisableGate.decide(
                readSettings: { throw failure }, homeDirectory: Self.home, yes: false,
                readLine: { asked = true; return "y" },
                write: { written += $0 }
            )
        }

        #expect(asked == false)
        #expect(written == "")
    }
}
