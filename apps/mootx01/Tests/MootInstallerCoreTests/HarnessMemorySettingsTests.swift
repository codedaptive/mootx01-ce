import Testing
import Foundation
@testable import MootInstallerCore

@Suite("HarnessMemorySettings")
struct HarnessMemorySettingsTests {
    enum StrictOutcome: Sendable, Equatable { case keep(Int), parseError(String), rejected }

    struct StrictRow: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let bytes: [UInt8]
        let expected: StrictOutcome
    }

    static let strictRows: [StrictRow] = [
        StrictRow(testDescription: "leading UTF-8 BOM is stripped",
                  bytes: [0xEF, 0xBB, 0xBF] + Array(#"{"keep":7}"#.utf8), expected: .keep(7)),
        StrictRow(testDescription: "malformed JSON carries the debug description",
                  bytes: Array(#"{"hooks":"#.utf8), expected: .parseError("Unexpected end of file during JSON parse. around line 1, column 8.")),
        StrictRow(testDescription: "empty file is a parse error",
                  bytes: [], expected: .parseError("Unable to parse empty data.")),
        StrictRow(testDescription: "bytes that are not UTF-8 are a parse error",
                  bytes: [0xFF, 0xFE, 0x7B], expected: .rejected),
    ]

    @Test("readSettingsStrict", arguments: strictRows)
    func readSettingsStrict(_ row: StrictRow) throws {
        let dir = try makeSandboxDir()
        defer { cleanupSandbox(dir) }
        let settingsURL = dir.appendingPathComponent("settings.json")
        try Data(row.bytes).write(to: settingsURL)

        let outcome: StrictOutcome
        do {
            let root = try HarnessMemorySettings.readSettingsStrict(at: settingsURL)
            outcome = .keep(root["keep"] as? Int ?? -1)
        } catch let error as HarnessMemorySettingsParseError {
            outcome = row.expected == .rejected ? .rejected : .parseError(error.detail)
        }
        #expect(outcome == row.expected)
    }
}
