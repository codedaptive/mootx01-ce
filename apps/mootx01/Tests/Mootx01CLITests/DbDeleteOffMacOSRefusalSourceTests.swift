// DbDeleteOffMacOSRefusalSourceTests.swift
//
// Source pin for the off-macOS refusal in `DbDeleteCommand.run()`
// (Sources/mootx01/Commands/DbCommand.swift). After the catalog's unknown,
// default, active and mounted checks, off macOS there is no owner-authentication
// mechanism, so a deletable name must be refused with
// `DbRefusal` (exit 1, no usage text) carrying the exact text below,
// and must not throw `ValidationError` (exit 64 with usage text).
//
// Why a source pin: the `#else` branch is compiled out on macOS, so no test
// on the host can execute it. This test reads DbCommand.swift and checks the
// text of that branch. The branch is bounded by anchors inside
// `DbDeleteCommand.run()`, and a missing anchor is a recorded failure, so a
// restructure cannot pass by matching nothing.
//
// Limit: this proves the source text of the branch, not its runtime behaviour
// off macOS. It does not check the exit code, the printed "Error: " line, or
// that the branch is reached on a non-macOS host.
//
// Not wrapped in `#if os(macOS)`: the branch is compiled out on macOS, and
// that is where this test runs, so the source is checked on every macOS run.

import Foundation
import Testing

@Suite("db delete off-macOS refusal (source pin)")
struct DbDeleteOffMacOSRefusalSourceTests {

    /// The statement the off-macOS `#else` branch must throw as `DbRefusal`.
    /// A raw string, so the backticks and quotes in the message are literal.
    private static let expectedThrow = #"throw DbRefusal("`db delete` requires owner authentication, which is unavailable on this platform; nothing was deleted.")"#

    /// `Sources/mootx01/Commands/DbCommand.swift`, resolved from this test file.
    private static var dbCommandURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // Mootx01CLITests/
            .deletingLastPathComponent()   // Tests/
            .deletingLastPathComponent()   // apps/mootx01/
            .appendingPathComponent("Sources/mootx01/Commands/DbCommand.swift")
    }

    @Test("off-macOS db delete throws DbRefusal with the exact text, never ValidationError")
    func offMacOSBranchThrowsDbRefusal() throws {
        let source = try String(contentsOf: Self.dbCommandURL, encoding: .utf8)

        guard let structStart = source.range(of: "struct DbDeleteCommand: AsyncParsableCommand {") else {
            Issue.record("struct DbDeleteCommand is not in DbCommand.swift; the source pin cannot run")
            return
        }
        guard let runStart = source.range(
            of: "func run() async throws {",
            range: structStart.upperBound..<source.endIndex)
        else {
            Issue.record("func run() async throws { is not in DbDeleteCommand; the source pin cannot run")
            return
        }
        // run()'s closing brace is the first line that is exactly four spaces and a brace.
        guard let runEnd = source.range(of: "\n    }\n", range: runStart.upperBound..<source.endIndex) else {
            Issue.record("the closing brace of DbDeleteCommand.run() is not found; the source pin cannot run")
            return
        }
        let runBody = runStart.upperBound..<runEnd.lowerBound
        guard let elseMarker = source.range(of: "#else", range: runBody) else {
            Issue.record("#else is not in DbDeleteCommand.run(); the off-macOS branch has moved or was removed")
            return
        }
        guard let endifMarker = source.range(of: "#endif", range: elseMarker.upperBound..<runBody.upperBound) else {
            Issue.record("#endif does not close the #else in DbDeleteCommand.run()")
            return
        }
        let offMacOSBranch = String(source[elseMarker.upperBound..<endifMarker.lowerBound])

        #expect(offMacOSBranch.contains(Self.expectedThrow),
                "the off-macOS #else branch of DbDeleteCommand.run() must throw DbRefusal with the exact refusal text")
        #expect(!offMacOSBranch.contains("ValidationError"),
                "the off-macOS #else branch of DbDeleteCommand.run() must not throw ValidationError (exit 64 with usage)")
    }

    /// The off-macOS `#else` branch of `DbDeleteCommand.run()`, or nil after
    /// recording why it cannot be read. Its anchors match those of
    /// `offMacOSBranchThrowsDbRefusal`, which keeps its own copy of the scan.
    private static func offMacOSBranch() throws -> String? {
        let source = try String(contentsOf: Self.dbCommandURL, encoding: .utf8)
        guard let structStart = source.range(of: "struct DbDeleteCommand: AsyncParsableCommand {") else {
            Issue.record("struct DbDeleteCommand is not in DbCommand.swift; the source pin cannot run")
            return nil
        }
        guard let runStart = source.range(
            of: "func run() async throws {",
            range: structStart.upperBound..<source.endIndex)
        else {
            Issue.record("func run() async throws { is not in DbDeleteCommand; the source pin cannot run")
            return nil
        }
        // run()'s closing brace is the first line that is exactly four spaces and a brace.
        guard let runEnd = source.range(of: "\n    }\n", range: runStart.upperBound..<source.endIndex) else {
            Issue.record("the closing brace of DbDeleteCommand.run() is not found; the source pin cannot run")
            return nil
        }
        let runBody = runStart.upperBound..<runEnd.lowerBound
        guard let elseMarker = source.range(of: "#else", range: runBody) else {
            Issue.record("#else is not in DbDeleteCommand.run(); the off-macOS branch has moved or was removed")
            return nil
        }
        guard let endifMarker = source.range(of: "#endif", range: elseMarker.upperBound..<runBody.upperBound) else {
            Issue.record("#endif does not close the #else in DbDeleteCommand.run()")
            return nil
        }
        return String(source[elseMarker.upperBound..<endifMarker.lowerBound])
    }

    /// The off-macOS branch opens the estate catalog, then routes the request
    /// through `refuseUndeletable(`, the refusal that is compiled on every
    /// platform, and only then throws the owner-authentication refusal. The
    /// order means an undeletable name gets its own refusal before the platform
    /// refusal is reached.
    @Test("off-macOS db delete opens the catalog, then refuseUndeletable, then the owner-authentication refusal")
    func offMacOSBranchRoutesThroughRefuseUndeletable() throws {
        guard let branch = try Self.offMacOSBranch() else { return }
        guard let opens = branch.range(of: "EstateOpen.catalog(selecting: nil)") else {
            Issue.record("EstateOpen.catalog(selecting: nil) is not in the off-macOS #else branch of DbDeleteCommand.run()")
            return
        }
        guard let refuses = branch.range(of: "refuseUndeletable(") else {
            Issue.record("refuseUndeletable( is not in the off-macOS #else branch of DbDeleteCommand.run(); the branch does not route through it")
            return
        }
        guard let authRefusal = branch.range(of: "requires owner authentication, which is unavailable on this platform") else {
            Issue.record("the owner-authentication refusal is not in the off-macOS #else branch of DbDeleteCommand.run()")
            return
        }
        #expect(opens.lowerBound < refuses.lowerBound,
                "EstateOpen.catalog(selecting: nil) must run before refuseUndeletable(")
        #expect(refuses.lowerBound < authRefusal.lowerBound,
                "refuseUndeletable( must run before the owner-authentication refusal")
    }
}
