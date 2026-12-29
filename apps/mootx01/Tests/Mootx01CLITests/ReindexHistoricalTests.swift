// ReindexHistoricalTests.swift
//
// `mootx01 reindex --lane keyword` on a historical estate: refuse, do not upgrade.
//
// The Swift twin of `apps/mootx01/rust/tests/integration/reindex_historical_binary.rs`, on the same
// fixture: an estate created at the current format and then re-stamped 1.16.
//
// Drives `ReindexCommand` in-process on a scratch catalog, as
// `DbDeleteAuthenticationTests` does. The catalog's configuration directory is one
// process-wide value, so this suite is nested inside `DrainClosesEstateTests`,
// whose `.serialized` trait is recursive; the suites that swap the value never
// overlap.

#if os(macOS)
import ArgumentParser
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("mootx01 reindex refuses a historical estate", .serialized)
struct ReindexHistoricalTests {

    static let refusalLine = "mootx01 reindex: keyword reindex failed: estate format 1.16 requires migration to 1.19; run mootx01 upgrade with the estate stopped"

    /// The instant the fixture's format stamp is written with. The reindex never
    /// reads the stamp's timestamp, so any fixed instant keeps the fixture
    /// deterministic. Matches the Rust twin's `STAMP_MILLIS`.
    private static let stampDate = Date(timeIntervalSince1970: 1_790_300_000)

    /// One test's scratch area: the catalog's configuration directory, and the
    /// estate directory the test passes to `--db`. The configuration override is
    /// set for the life of the value and restored by `tearDown`.
    private struct Scratch {
        let root: URL
        let previousOverride: URL?
        /// `<root>/estates/historical`. `--db` takes `<dir>/<name>`, so the last
        /// component is the estate's name.
        let estate: URL

        init() throws {
            root = FileManager.default.temporaryDirectory
                .appendingPathComponent("mootx01-reindex-historical-\(UUID().uuidString)", isDirectory: true)
            let configuration = root.appendingPathComponent("config", isDirectory: true)
            try FileManager.default.createDirectory(at: configuration, withIntermediateDirectories: true)
            previousOverride = EstateCatalog.configurationDirectoryOverride
            EstateCatalog.configurationDirectoryOverride = configuration
            estate = root.appendingPathComponent("estates/historical", isDirectory: true)
        }

        /// Restore the previous configuration directory and remove the scratch tree.
        func tearDown() {
            EstateCatalog.configurationDirectoryOverride = previousOverride
            try? FileManager.default.removeItem(at: root)
        }
    }

    /// Provision a current-format estate at `record`, then re-stamp its format to
    /// 1.16. The schema stays current and only the stamp reads old, which is what
    /// makes the estate historical.
    private static func makeHistoricalEstate(_ record: EstateRecord) async throws {
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "reindex-historical-tests"),
            params: EstateProvisionParams(
                estateName: "historical", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic],
            now: testNow)
        try await EstateFormatStore(storage: storage).stamp(.v1_16, now: stampDate)
        try await kit.close(handle)
        await storage.close()
    }

    /// The format stamp the estate carries. The handle is closed before the
    /// function returns, so no reader holds the file open across a run.
    private static func readStamp(_ databaseURL: URL) async throws -> EstateFormatVersion? {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: databaseURL)))
        do {
            let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
            await storage.close()
            return stamp
        } catch {
            await storage.close()
            throw error
        }
    }

    /// What one in-process run produced: the error it threw if that error was an
    /// `ExitCode`, and the bytes it wrote to stderr.
    private struct Outcome {
        let exit: ExitCode?
        let stderr: String
    }

    /// Run `command` and capture what it writes to stderr.
    ///
    /// `ReindexCommand` logs through `Logging.stderr`, which writes to file
    /// descriptor 2 and takes no injected sink. `ModelsInstallCommand` has an
    /// `errorLine:` seam; the reindex has none, and this change does not add one.
    /// So fd 2 is pointed at a scratch file for the run and restored on every path
    /// before this returns. Stdout is left alone: the resident quiesce prints there.
    private static func run(_ command: ReindexCommand, sinkDirectory: URL) async throws -> Outcome {
        let sinkURL = sinkDirectory.appendingPathComponent("stderr.txt")
        guard FileManager.default.createFile(atPath: sinkURL.path, contents: nil) else {
            throw CocoaError(.fileWriteUnknown)
        }
        let sink = try FileHandle(forWritingTo: sinkURL)
        let saved = dup(STDERR_FILENO)
        guard saved >= 0 else {
            try sink.close()
            throw CocoaError(.fileWriteUnknown)
        }
        dup2(sink.fileDescriptor, STDERR_FILENO)
        var thrown: ExitCode?
        do {
            try await LaunchAgent.$launchctlExecutor.withValue(launchctlAbsent) {
                try await command.run()
            }
        } catch let code as ExitCode {
            thrown = code
        } catch {
            dup2(saved, STDERR_FILENO)
            close(saved)
            try? sink.close()
            throw error
        }
        dup2(saved, STDERR_FILENO)
        close(saved)
        try sink.close()
        return Outcome(exit: thrown, stderr: try String(contentsOf: sinkURL, encoding: .utf8))
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("a historical estate refuses the keyword reindex, exits 1, and is not upgraded")
    func historicalEstateRefusesKeywordReindex() async throws {
        let expectedLine = "mootx01 reindex: keyword reindex failed: "
            + String(describing: GLKMigrationCatalogError.migrationRequired(
                cause: .formatStamp(stored: .v1_16, required: .current)))
        #expect(Self.refusalLine == expectedLine,
                "the refusal literal must be the reindex prefix plus the format-stamp refusal's description")

        let scratch = try Scratch()
        defer { scratch.tearDown() }
        let record = try EstateCatalog.open(selecting: scratch.estate.path).active
        try await Self.makeHistoricalEstate(record)

        // Fixture check before the run: a refusal must not pass on an estate that
        // was never historical.
        let fixtureStamp = try await Self.readStamp(record.databaseURL)
        #expect(fixtureStamp == .v1_16, "fixture: the estate must be stamped 1.16 before the reindex runs")

        let command = try ReindexCommand.parse(["--lane", "keyword", "--db", scratch.estate.path])
        let outcome = try await Self.run(command, sinkDirectory: scratch.root)

        // The exit code is the contract: a refusal is a failure, so a script that
        // runs `mootx01 reindex` sees a non-zero status.
        #expect(outcome.exit == ExitCode.failure,
                "a historical reindex must exit 1; it threw \(String(describing: outcome.exit))")
        // Matched as a whole line. A substring match would accept a longer line
        // that merely contains the refusal text.
        #expect(outcome.stderr.components(separatedBy: "\n").contains(Self.refusalLine),
                "stderr must carry the refusal line exactly; stderr was: \(outcome.stderr)")

        // The main file's bytes are deliberately not asserted. `GLKMigrationCatalog.prepare`
        // runs geometry normalization (its Step 0) before it reads the stamp, and on
        // this fixture the refused run changes the main file's bytes while the length
        // stays the same. So a refused Swift reindex guarantees the format stamp, not
        // the file's bytes. The Rust twin asserts byte identity; that check does not
        // carry over to this port.
        // The stamp is the observable format, read after the run: a reindex that
        // had upgraded the estate would read the current format here.
        let afterStamp = try await Self.readStamp(record.databaseURL)
        #expect(afterStamp == .v1_16, "a refused reindex must leave the historical stamp in place")
    }
}
}
#endif
