#if os(macOS)
import Foundation
import GeniusLocusKit
import Testing
@testable import mootx01

extension DrainClosesEstateTests {
@Suite("upgrade encrypt migration declaration", .serialized)
struct UpgradeEncryptMigrationDeclarationTests {
    private func withEstate(manifest: String? = nil, _ body: (EstateRecord) throws -> Void) throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("mootx01-upgrade-declaration-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let record = EstateRecord(name: "work", directory: root.appendingPathComponent("work", isDirectory: true),
                                  kind: .registered)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try manifest?.write(to: record.manifestURL, atomically: true, encoding: .utf8)
        try body(record)
    }

    private static func manifest(_ encryption: String) -> String {
        #"{"fileVersion":1,"name":"work","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"\#(encryption)","created":"2020-01-01T00:00:00Z"}"#
    }

    enum ClearCase: CaseIterable, Sendable { case plaintext, encrypted, empty, missing, refused }

    @Test(arguments: ClearCase.allCases)
    func clearPlaintextDeclarationBeforeKey(_ row: ClearCase) throws {
        let scratch = try RefreshManifestScratch()
        defer { scratch.tearDown() }
        try #require(scratch.catalogIsScratch)
        let estate = scratch.record
        switch row {
        case .plaintext, .refused: try writeDeclaration(for: estate, encryption: .plaintext, format: .v1_18)
        case .encrypted: try writeDeclaration(for: estate, encryption: .encrypted, format: .v1_18)
        case .empty: try Data().write(to: estate.manifestURL)
        case .missing: break
        }
        let before = try refreshManifestBytes(of: estate)
        if row == .refused {
            try Data(repeating: 0xA7, count: 4096).write(to: estate.databaseURL)
            #expect(throws: EstateOpenPosture.PostureMismatch.plaintextDeclaredOnNonPlaintextFile) {
                try UpgradeCommand.clearPlaintextDeclarationBeforeKey(estate: estate)
            }
            #expect(try refreshManifestBytes(of: estate) == before)
            return
        }
        try Data("SQLite format 3\0".utf8).write(to: estate.databaseURL)
        let cleared = try UpgradeCommand.clearPlaintextDeclarationBeforeKey(estate: estate)
        if row == .plaintext {
            #expect(cleared)
            #expect(try refreshManifestBytes(of: estate) == nil)
        } else {
            #expect(!cleared)
            #expect(try refreshManifestBytes(of: estate) == before)
        }
    }

    enum Step: Error { case clear, key, migrate, record }

    struct OrderRow: Sendable {
        let failing: Step?
        var clears = true
        let calls: [Step]
        let ending: String
    }

    private static func ending(_ outcome: UpgradeCommand.EncryptMigrationOutcome<Int>) -> String {
        switch outcome {
        case let .clearFailed(error): return "clear failed: \(error)"
        case let .keyFailed(error, declarationCleared): return "key failed: \(error), cleared: \(declarationCleared)"
        case let .migrateFailed(error): return "migrate failed: \(error)"
        case let .encrypted(migrated, recordFailure?): return "encrypted \(migrated), record failed: \(recordFailure)"
        case let .encrypted(migrated, nil): return "encrypted \(migrated), recorded"
        }
    }

    @Test("the steps run clear, key, migrate, record and stop at the first failure", arguments: [
        OrderRow(failing: nil, calls: [.clear, .key, .migrate, .record], ending: "encrypted 7, recorded"),
        OrderRow(failing: .clear, calls: [.clear], ending: "clear failed: clear"),
        OrderRow(failing: .key, calls: [.clear, .key], ending: "key failed: key, cleared: true"),
        OrderRow(failing: .key, clears: false, calls: [.clear, .key], ending: "key failed: key, cleared: false"),
        OrderRow(failing: .migrate, calls: [.clear, .key, .migrate], ending: "migrate failed: migrate"),
        OrderRow(failing: .record, calls: [.clear, .key, .migrate, .record],
                 ending: "encrypted 7, record failed: record"),
    ])
    func theStepsRunInOrder(_ row: OrderRow) {
        var calls: [Step] = []
        var migratedKeys: [String] = []
        func run(_ step: Step) throws {
            calls.append(step)
            if step == row.failing { throw step }
        }
        let outcome = UpgradeCommand.encryptMigrationInOrder(
            clear: {
                try run(.clear)
                return row.clears
            },
            provideKey: {
                try run(.key)
                return "provided"
            },
            migrate: { (key: String) in
                migratedKeys.append(key)
                try run(.migrate)
                return 7
            },
            record: { try run(.record) })

        #expect(calls == row.calls)
        #expect(migratedKeys == (row.calls.contains(.migrate) ? ["provided"] : []))
        #expect(Self.ending(outcome) == row.ending)
    }

    @Test("the encrypted posture is written with no declaration to keep")
    func theWriteReceivesEncryptedAndNoDeclaration() throws {
        try withEstate { estate in
            var encryptions: [EstateManifest.Encryption] = []
            var declarations: [EstateManifest.Encryption?] = []
            try UpgradeCommand.recordEncryptedAfterMigration(
                estate: estate, now: Date(timeIntervalSince1970: 0),
                write: { _, encryption, declaration, _ in
                    encryptions.append(encryption)
                    declarations.append(declaration)
                })
            #expect(encryptions == [.encrypted])
            #expect(declarations == [nil])
        }
    }

    @Test("the production write replaces a plaintext declaration over a ciphertext file")
    func theProductionWriteRecordsEncrypted() throws {
        try withEstate(manifest: Self.manifest("plaintext")) { estate in
            try Data(repeating: 0xA7, count: 4096).write(to: estate.databaseURL)
            try UpgradeCommand.recordEncryptedAfterMigration(
                estate: estate, now: Date(timeIntervalSince1970: 0))
            #expect(try EstateCatalog.readManifest(of: estate).encryption == .encrypted)
        }
    }
}
}
#endif
