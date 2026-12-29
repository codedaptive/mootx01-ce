// EstateEncryptionMigratorTests.swift
//
// Source-level guards for the encryption offer owned by `mootx01 upgrade`.

import Foundation
import Testing

#if os(macOS)

@Suite("Estate encryption migration offer")
struct EstateEncryptionMigratorTests {

    // UpgradeCommand lives in the mootx01 executable target, which this test
    // target cannot import, so the offer's structural requirements are asserted
    // at the source level.

    private var commandsDirectory: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()   // MootInstallerCoreTests
            .deletingLastPathComponent()   // Tests
            .deletingLastPathComponent()   // apps/mootx01
            .appendingPathComponent("Sources/mootx01/Commands")
    }

    @Test("UpgradeCommand gates the offer on plaintext detection and a TTY")
    func upgradeCommandGatesTheOffer() throws {
        let source = try String(
            contentsOf: commandsDirectory.appendingPathComponent("UpgradeCommand.swift"),
            encoding: .utf8)
        #expect(source.contains("EstateOpenPosture.fileState"),
            "the offer must classify via the shared detection function, never by guessing")
        #expect(source.contains("isatty"),
            "a non-TTY invocation must never prompt and never migrate")
        #expect(source.contains("EstateEncryptionMigrator.migrate"),
            "the accepted offer must run the migrator, not a bespoke path")
        #expect(source.contains("EstateOpenPosture.provideKeyWithOrigin(for:"),
            "key provisioning must go through EstateOpenPosture's custody, and take the key's origin from it")
        #expect(!source.contains("EstateOpenPosture.provideKey(for:"),
            "the retired EstateOpenPosture.provideKey(for:) call must be gone: it returns no origin")
    }

    @Test("No other command detects or prompts for estate encryption migration")
    func noOtherCommandOffersMigration() throws {
        // `mootx01 upgrade` is the ONLY migration vehicle.
        // resolveOpenPosture callers (serve/drain/dream) classify to OPEN,
        // which is allowed; what no other command may do is drive migration.
        for name in ["ServeCommand", "DrainCommand", "DreamCommand",
                     "InstallCommand", "DbCommand"] {
            let url = commandsDirectory.appendingPathComponent("\(name).swift")
            let source = try String(contentsOf: url, encoding: .utf8)
            #expect(!source.contains("EstateEncryptionMigrator"),
                "\(name) must not reference the migrator — upgrade is the only vehicle")
        }
    }
}

#endif
