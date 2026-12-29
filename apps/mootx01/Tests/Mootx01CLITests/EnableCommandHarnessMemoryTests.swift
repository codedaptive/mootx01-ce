import ArgumentParser
import Foundation
import Testing
@testable import mootx01
import MootInstallerCore

@Suite("Enable harness-memory command")
struct EnableCommandHarnessMemoryTests {
    struct Row: Sendable, CustomTestStringConvertible {
        let testDescription: String
        let alreadyEnabled: Bool
        var reachable = true
        let yes: Bool
        let input: [String]
        let hookInstalled: Bool
        let outputLine: String
        var errorLines: [String] = []
        var exitCode: ExitCode?
    }

    static let rows = [
        Row(testDescription: "declined at the command", alreadyEnabled: false, yes: false, input: ["n"],
            hookInstalled: false, outputLine: "Cancelled — no changes made.\n"),
        Row(testDescription: "re-enable", alreadyEnabled: true, yes: true, input: [],
            hookInstalled: true, outputLine: "  · ~/.claude/settings.json already configured (no changes)\n"),
        Row(testDescription: "daemon down", alreadyEnabled: false, reachable: false, yes: true, input: [],
            hookInstalled: false, outputLine: "",
            errorLines: [
                "  ✗ MOOTx01 daemon not reachable at port 1.",
                "  Run `mootx01 serve` or check that the daemon is installed and running.",
                "  Harness Memory Mode without a reachable estate would leave the session",
                "  with no memory at all — refusing to enable.",
            ],
            exitCode: .failure),
    ]

    @Test("enableHarnessMemory leaves settings.json as it found it", arguments: rows)
    func enableHarnessMemory(row: Row) async throws {
        let home = try makeEnableHarnessHome()
        defer { try? FileManager.default.removeItem(at: home) }
        let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
        let claudeDir = settingsURL.deletingLastPathComponent()
        if row.alreadyEnabled {
            try HarnessMemorySettings.enable(settingsURL: settingsURL, homeDirectory: home)
        }
        let before = try Data(contentsOf: settingsURL)
        let backups = { try FileManager.default.contentsOfDirectory(atPath: claudeDir.path).filter { $0.contains("mootx01-bak") }.sorted() }
        let backupsBefore = try backups()
        let treeBefore = FileManager.default.subpaths(atPath: home.path)?.sorted()

        var input = row.input
        var printed = ""
        var errors: [String] = []
        var thrown: ExitCode?
        do {
            try await EnableCommand.enableHarnessMemory(
                homeDirectory: home, port: 1, daemon: IngestOfferDaemonStub(reachable: row.reachable), yes: row.yes,
                ingestAll: false,
                readLine: { input.isEmpty ? nil : input.removeFirst() },
                write: { printed += $0 },
                writeError: { errors.append($0) }
            )
        } catch let error as ExitCode {
            thrown = error
        }

        #expect(thrown == row.exitCode)
        #expect(errors == row.errorLines)
        #expect(try Data(contentsOf: settingsURL) == before)
        #expect(try backups() == backupsBefore)
        #expect(FileManager.default.fileExists(atPath: HarnessMemoryPaths.hookScriptURL(homeDirectory: home).path) == row.hookInstalled)
        #expect(FileManager.default.fileExists(atPath: HarnessMemoryPaths.globalCLAUDEMDURL(homeDirectory: home).path) == row.hookInstalled)
        if row.hookInstalled {
            #expect(printed.contains(row.outputLine))
        } else {
            #expect(FileManager.default.subpaths(atPath: home.path)?.sorted() == treeBefore)
            if row.outputLine.isEmpty {
                #expect(printed.isEmpty)
            } else {
                #expect(printed.hasSuffix(row.outputLine))
            }
        }
    }

    @Test("enableHarnessMemory prints each step line in order, naming a backup only when settings.json existed",
          arguments: [true, false])
    func enableHarnessMemorySteps(withSettings: Bool) async throws {
        let home = try makeEnableHarnessHome(withSettings: withSettings)
        defer { try? FileManager.default.removeItem(at: home) }
        let hookPath = HarnessMemoryPaths.hookScriptURL(homeDirectory: home).path
        let claudeDir = MootPaths.globalClaudeSettingsURL(homeDirectory: home).deletingLastPathComponent()

        var printed = ""
        try await EnableCommand.enableHarnessMemory(
            homeDirectory: home, port: 1, daemon: IngestOfferDaemonStub(), yes: true, ingestAll: false,
            readLine: { nil }, write: { printed += $0 }, writeError: { _ in }
        )

        let settingsLine = withSettings
            ? "  ✓ ~/.claude/settings.json updated (backup written)\n"
            : "  ✓ ~/.claude/settings.json updated\n"
        #expect(printed.contains(settingsLine + "  ✓ hook installed: \(hookPath)\n  ✓ memory-governance block merged into ~/.claude/CLAUDE.md\n  ✓ Harness Memory Mode enabled\n\n"))
        let backups = try FileManager.default.contentsOfDirectory(atPath: claudeDir.path).filter { $0.contains("mootx01-bak") }
        #expect(backups.count == (withSettings ? 1 : 0))
    }

    @Test("harnessMemorySummary is the consent text both ports print")
    func harnessMemorySummary() {
        #expect(EnableCommand.harnessMemorySummary(hookPath: "/h/hook.sh") == "\nHarness Memory Mode will make these changes:\n\n  1. ~/.claude/settings.json  — set \"autoMemoryEnabled\": false\n                              — add a PreToolUse hook entry\n     (backup written before edit)\n  2. /h/hook.sh\n     installed, made executable\n  3. ~/.claude/CLAUDE.md  — append memory-governance block\n     (created if absent)\n\nProject memory writes will be intercepted and filed in the MOOTx01 estate.\nDisable with `mootx01 disable harness-memory` to reverse all changes.\n\n")
    }
}
