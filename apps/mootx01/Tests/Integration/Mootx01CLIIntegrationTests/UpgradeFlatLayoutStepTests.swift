#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("upgrade flat-layout step", .serialized, .quietOutput)
struct UpgradeFlatLayoutStepTests {
    private typealias Scratch = UpgradeFlatLayoutStepSupport.Scratch
    private static let resumeAdvice = UpgradeFlatLayoutStepSupport.resumeAdvice

    /// Both layouts hold a database and the catalog estate cannot be proved free of user
    /// content (its estate.json is unreadable, so the check refuses before any key lookup).
    /// The step throws the typed conflict refusal, prints the two-estates line, and does not
    /// print the resume advice: nothing was moved. Both databases stay where they were.
    @Test func aRefusedReclaimThrowsTheConflictWithoutTheResumeAdvice() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try scratch.writeFlatDatabase()
        try FileManager.default.createDirectory(at: scratch.record.directory, withIntermediateDirectories: true)
        #expect(FileManager.default.createFile(atPath: scratch.record.databaseURL.path, contents: Data("catalog".utf8)))
        #expect(FileManager.default.createFile(atPath: scratch.record.manifestURL.path, contents: Data("not json".utf8)))

        let outcome = try await UpgradeFlatLayoutStepSupport.adoptCapturingStdout(scratch)

        var conflict = false
        if case .flatLayoutConflict(_, _, .unreadable?)? = outcome.thrown as? UpgradeCommand.StepRefusal { conflict = true }
        #expect(conflict, "the step must throw the typed conflict refusal, got \(String(describing: outcome.thrown))")
        #expect(outcome.stdout.contains("✗ estate layout: two default estates found and nothing was changed."),
                "stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains(Self.resumeAdvice),
                "a refusal that changed nothing must not advise resuming; stdout: \(outcome.stdout)")
        #expect(!outcome.stdout.contains("estate layout migration failed"), "stdout: \(outcome.stdout)")
        #expect(FileManager.default.fileExists(atPath: scratch.flatDatabase.path))
        #expect(try Data(contentsOf: scratch.record.databaseURL) == Data("catalog".utf8))
    }

    /// The move itself fails: the default record's directory cannot be created because its
    /// parent is read-only. The step prints the failure with the resume advice and rethrows
    /// the file-system error unchanged, not a refusal. The flat database stays in place.
    @Test(arguments: [true, false])
    func aFailedMovePrintsTheResumeAdviceAndRethrowsTheOwnerError(catalogPresent: Bool) async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try scratch.writeFlatDatabase()
        if !catalogPresent {
            try FileManager.default.removeItem(at: scratch.root.appendingPathComponent("estatecatalog.json", isDirectory: false))
        }
        let parent = scratch.record.directory.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)
        // 0o555: read and traverse for everyone, write for nobody, so `databases/default` cannot be made.
        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: parent.path)
        try #require(!FileManager.default.isWritableFile(atPath: parent.path),
                     "the databases directory must refuse writes for this gate")

        let outcome = try await UpgradeFlatLayoutStepSupport.adoptCapturingStdout(scratch)

        let thrown = try #require(outcome.thrown, "a failed move must throw; stdout: \(outcome.stdout)")
        #expect(!(thrown is UpgradeCommand.StepRefusal), "a failed move is the owner's error, not a refusal: \(thrown)")
        #expect(!(thrown is EstateCatalogError), "the step must reach the move: \(thrown)")
        #expect(outcome.stdout.contains("✗ estate layout migration failed: "), "stdout: \(outcome.stdout)")
        #expect(outcome.stdout.contains(Self.resumeAdvice), "stdout: \(outcome.stdout)")
        #expect(FileManager.default.fileExists(atPath: scratch.flatDatabase.path))
    }

    @Test func aLoneFlatEstateMovesIntoTheDefaultEstatesDirectory() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try scratch.writeFlatDatabase()

        let outcome = try await UpgradeFlatLayoutStepSupport.adoptCapturingStdout(scratch)

        #expect(outcome.thrown == nil)
        #expect(outcome.stdout == "  ✓ estate layout: flat estate moved from \(scratch.root.path) into the default estate's directory\n")
        #expect(!FileManager.default.fileExists(atPath: scratch.flatDatabase.path))
        #expect(try Data(contentsOf: scratch.record.databaseURL) == Data("flat".utf8))
    }
}
#endif
