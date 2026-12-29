import ArgumentParser
import Testing
@testable import mootx01

@Suite("Harness memory command flags")
struct HarnessMemoryCommandFlagTests {
    static let yesRows: [(String, [String], Bool)] = [
        ("enable -y", ["harness-memory", "-y"], true),
        ("enable --yes", ["harness-memory", "--yes"], true),
        ("enable no flag", ["harness-memory"], false),
        ("disable -y", ["harness-memory", "-y"], true),
        ("disable --yes", ["harness-memory", "--yes"], true),
        ("disable no flag", ["harness-memory"], false),
    ]

    @Test("-y and --yes set yes on enable and disable", arguments: yesRows)
    func yesFlag(row: (String, [String], Bool)) throws {
        let (name, args, expected) = row
        let parsed = name.hasPrefix("enable")
            ? try EnableCommand.parse(args).yes
            : try DisableCommand.parse(args).yes
        #expect(parsed == expected)
    }

    @Test("--restore-all with --no-restore is a usage error, exit 64")
    func restorePair() throws {
        #expect(DisableCommand.restorePairConflict
            == "Error: '--restore-all' and '--no-restore' are mutually exclusive.")
        do {
            _ = try DisableCommand.parse(["harness-memory", "--restore-all", "--no-restore"])
            Issue.record("parse accepted both flags")
        } catch {
            #expect(DisableCommand.exitCode(for: error).rawValue == 64)
        }
        #expect(try DisableCommand.parse(["harness-memory", "--restore-all"]).restoreAll)
        #expect(try DisableCommand.parse(["harness-memory", "--no-restore"]).noRestore)
    }
}
