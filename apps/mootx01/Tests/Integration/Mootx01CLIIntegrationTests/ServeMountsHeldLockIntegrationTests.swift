#if os(macOS)
import Foundation
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing
@_spi(Testing) import GeniusLocusKit
@testable import mootx01

private func heldLockProbe(_ database: URL) throws -> (Int32, String, String) {
    let child = Process()
    let output = Pipe()
    let errors = Pipe()
    child.executableURL = URL(fileURLWithPath: "/usr/bin/sqlite3")
    child.arguments = ["-cmd", ".timeout 0", database.path,
                       "PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE; SELECT 42;"]
    child.standardOutput = output
    child.standardError = errors
    try child.run()
    child.waitUntilExit()
    return (child.terminationStatus,
            String(decoding: output.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self),
            String(decoding: errors.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self))
}

@Suite("ServeMounts.openAll: held SQLite lock", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct ServeMountsHeldLockIntegrationTests {
    private enum Repetition {
        case directory, directorySymlink, fileSymlink, fileHardLink
    }

    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3")))
    func aSkippedMountKeepsTheServedDatabasesLock() async throws {
        try await check(.directory)
    }

    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3")))
    func aDirectorySymlinkMountKeepsTheServedDatabasesLock() async throws {
        try await check(.directorySymlink)
    }

    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3")))
    func aFileSymlinkMountKeepsTheServedDatabasesLock() async throws {
        try await check(.fileSymlink)
    }

    @Test(.enabled(if: FileManager.default.isExecutableFile(atPath: "/usr/bin/sqlite3")))
    func aFileHardLinkMountKeepsTheServedDatabasesLock() async throws {
        try await check(.fileHardLink)
    }

    private func duplicateRecord(_ repetition: Repetition, scratch: MultiEstateMountScratch,
                                 served: EstateRecord) throws -> EstateRecord {
        let directory = scratch.estates.appendingPathComponent("dup", isDirectory: true)
        switch repetition {
        case .directory:
            return EstateRecord(name: "dup", directory: served.directory, kind: .transient)
        case .directorySymlink:
            try FileManager.default.createSymbolicLink(at: directory, withDestinationURL: served.directory)
        case .fileSymlink, .fileHardLink:
            try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
            let database = directory.appendingPathComponent("estate.sqlite")
            switch repetition {
            case .fileSymlink:
                try FileManager.default.createSymbolicLink(at: database, withDestinationURL: served.databaseURL)
            default:
                try FileManager.default.linkItem(at: served.databaseURL, to: database)
            }
        }
        return EstateRecord(name: "dup", directory: directory, kind: .transient)
    }

    private func check(_ repetition: Repetition) async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let directory = scratch.estates.appendingPathComponent("held", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let served = EstateRecord(name: "held", directory: directory, kind: .transient)
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: served.databaseURL, busyTimeout: 0))
        let schema = SchemaDeclaration(kitID: "LockProbe", version: 1,
            tables: [TableDeclaration(name: "lock_probe", columns: [.text("id")], primaryKey: ["id"])])
        let initial = try SQLiteStorage(configuration: configuration)
        try await initial.open(schema: schema)
        await initial.close()
        let duplicate = try duplicateRecord(repetition, scratch: scratch, served: served)
        let storage = try SQLiteStorage(configuration: configuration)
        let reads = MountHeaderReads()
        let log = PlatformLogRecorder()
        do {
            let (_, stderr) = try await MultiEstateMountCloseFailureTests.capturingStderr(in: scratch) {
                try await storage.transaction(isolation: .serializable) { _ in
                    let before = try heldLockProbe(served.databaseURL)
                    #expect(before.0 != 0 && before.2.contains("database is locked"), "before: \(before)")
                    let prepared = ServeMounts.Prepared(record: duplicate, recorded: false, flagged: true, encryption: .plaintext, declaration: nil)
                    let opened = await ServeMounts.$databaseHeaderReadProbe.withValue({ reads.record($0) }) {
                        await ServeMounts.$platformLogSink.withValue({ log.record($0) }) {
                            await ServeMounts.openAll([prepared], kit: GeniusLocusKit(), owner: FormatStampFixture.owner(),
                                residency: FormatStampFixture.residency(), port: FormatStampFixture.port,
                                served: served, servedEstateUUID: UUID(), now: testNow, rawArguments: ["dup"])
                        }
                    }
                    #expect(opened.isEmpty)
                    #expect(reads.value.isEmpty)
                    let after = try heldLockProbe(served.databaseURL)
                    #expect(after.0 != 0 && after.2.contains("database is locked"), "after: \(after)")
                }
            }
            let reason: String
            switch repetition {
            case .directory, .directorySymlink:
                reason = "the estate directory \(duplicate.directory.path) is already served; an estate is served once"
            case .fileSymlink, .fileHardLink:
                reason = "the estate file \(duplicate.databaseURL.path) is already served; an estate is served once"
            }
            let expected = MountSkipServe.skipLine("dup", reason: reason, recorded: false, flagged: true)
            #expect(stderr.components(separatedBy: "\n").contains(expected))
            #expect(log.value.count == 1 && log.value.first?.privateMessage == expected)
            await storage.close()
        } catch {
            await storage.close()
            throw error
        }
        let released = try heldLockProbe(served.databaseURL)
        #expect(released.0 == 0 && released.1 == "exclusive\n42\n" && released.2.isEmpty, "released: \(released)")
    }
}
#endif
