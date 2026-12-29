#if os(macOS)
import Foundation
@_spi(Testing) import GeniusLocusKit
import Testing
@testable import mootx01

@Suite("upgrade flat-layout step: key custody", .serialized, .quietOutput)
struct UpgradeFlatLayoutStepKeyTests {
    private typealias Scratch = UpgradeFlatLayoutStepSupport.Scratch

    @Test func aHeldDestinationKeyIsTheKeyConflictRefusal() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try scratch.writeFlatDatabase()

        let outcome = try await UpgradeFlatLayoutStepSupport.adoptCapturingStdout(scratch) { _, destination in
            throw EstateOpenPosture.Error.keyConflict(destination: destination)
        }

        var destination: URL?
        if case .flatLayoutKeyConflict(let url)? = outcome.thrown as? UpgradeCommand.StepRefusal { destination = url }
        #expect(destination?.path == scratch.record.databaseURL.path, "thrown \(String(describing: outcome.thrown))")
        #expect(outcome.stdout == "  ✗ estate layout: the key held for \(scratch.record.databaseURL.path) cannot be shown to be this estate's; the flat estate was not moved.\n")
        #expect(try Data(contentsOf: scratch.flatDatabase) == Data("flat".utf8))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
    }

    @Test func anUnavailableKeychainIsTheOwnerErrorWithTheResumeAdvice() async throws {
        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try scratch.writeFlatDatabase()

        let outcome = try await UpgradeFlatLayoutStepSupport.adoptCapturingStdout(scratch) { _, _ in
            throw EstateOpenPosture.Error.keychainUnavailable("locked")
        }

        let thrown = try #require(outcome.thrown)
        guard case EstateOpenPosture.Error.keychainUnavailable("locked") = thrown else {
            Issue.record("expected the Keychain's own error, got \(thrown)"); return
        }
        #expect(outcome.stdout == "  ✗ estate layout migration failed: estate encryption key unavailable from the Keychain: locked\n    Completed moves remain in place. Run the command again to resume.\n")
        #expect(String(describing: UpgradeCommand.UpgradeFailure.estateStep(.flatLayoutAdoption, cause: .thrown(thrown)))
            == "upgrade estate step flat-layout-adoption failed: estate encryption key unavailable from the Keychain: locked. Run `mootx01 upgrade` to retry.")
        #expect(try Data(contentsOf: scratch.flatDatabase) == Data("flat".utf8))
        #expect(!FileManager.default.fileExists(atPath: scratch.record.databaseURL.path))
    }
}
#endif
