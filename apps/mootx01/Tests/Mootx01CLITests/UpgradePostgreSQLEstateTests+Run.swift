// UpgradePostgreSQLEstateTests+Run.swift
//
// UpgradePostgreSQLEstateTests' scratch catalog, the registered PostgreSQL estate, and the
// in-process `upgrade --backfill-only` run with its stdout capture.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes
import Testing
@testable import MootInstallerCore
@testable import mootx01

/// The name each test registers its estate under, and the name `--db` selects.
private let upgradePGEstateName = "pgestate"

private enum UpgradePGKeyProviderError: Error {
    case unexpectedKeyProvision
}

extension DrainClosesEstateTests.UpgradePostgreSQLEstateTests {
    // MARK: - Scratch area

    /// One test's scratch area: the catalog's configuration directory, and the
    /// estate directory the registered record points at. The configuration
    /// override is set for the life of the value and restored by `tearDown`.
    struct Scratch {
        let root: URL
        let previousOverride: URL?
        /// `<root>/estates/pgestate`. The registered record's directory holds the
        /// manifest and the process marker; the PostgreSQL database lives on the
        /// server, not here.
        let estate: URL

        init() throws {
            root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-upgrade-pg-\(UUID().uuidString)", isDirectory: true)
            let configuration = root.appendingPathComponent("config", isDirectory: true)
            try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
            previousOverride = EstateCatalog.configurationDirectoryOverride
            EstateCatalog.configurationDirectoryOverride = configuration
            estate = root.appendingPathComponent("estates/\(upgradePGEstateName)", isDirectory: true)
        }

        /// Restore the previous configuration directory and remove the scratch tree.
        func tearDown() {
            EstateCatalog.configurationDirectoryOverride = previousOverride
            try? FileManager.default.removeItem(at: root)
        }
    }

    /// Create the estate directory and register the PostgreSQL estate under
    /// `upgradePGEstateName`. The catalog stores the connection string, so the
    /// scratch configuration directory holds the password; `tearDown` removes it.
    static func registerEstate(_ url: String, in scratch: Scratch) throws {
        try FileManager.default.createDirectory(at: scratch.estate, withIntermediateDirectories: true)
        var catalog = try EstateCatalog.open()
        try catalog.register(
            name: upgradePGEstateName,
            directory: scratch.estate,
            backend: .postgresql(connectionString: url))
    }

    /// The command a scripted run gives: the estate-only sequence, against the
    /// registered estate.
    static func backfillCommand() throws -> UpgradeCommand {
        try UpgradeCommand.parse(["--backfill-only", "--db", upgradePGEstateName])
    }

    /// What one in-process run produced: the error it threw if that error was an
    /// `ExitCode`, and the bytes it wrote to stdout.
    struct Outcome {
        let exit: ExitCode?
        let stdout: String
    }

    static func runUpgrade(_ command: UpgradeCommand, sinkDirectory: URL) async throws -> Outcome {
        let capture = await OutputRecording.capture {
            try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                try await UpgradeCommand.$keyProvider.withValue({ _ in
                    throw UpgradePGKeyProviderError.unexpectedKeyProvision
                }) {
                    try await command.run()
                }
            }
        }
        switch capture.result {
        case .success: return Outcome(exit: nil, stdout: capture.stdout)
        case .failure(let code as ExitCode): return Outcome(exit: code, stdout: capture.stdout)
        case .failure(let error): throw error
        }
    }

    /// The lines of `stdout` the ladder and the archive can print: every line that
    /// names PostgreSQL, and every per-relation line. Other steps print other
    /// lines, and those are not part of this contract.
    static func contractLines(_ stdout: String) -> [String] {
        stdout.components(separatedBy: "\n").filter {
            $0.contains("PostgreSQL") || $0.contains(" -> moot_archive.")
        }
    }
}
#endif
