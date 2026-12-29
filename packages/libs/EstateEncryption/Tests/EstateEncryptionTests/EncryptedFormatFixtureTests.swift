// EncryptedFormatFixtureTests.swift
//
// The cross-port file-format gate, contract checks G1 to G8. The specification is ESTATEENCRYPTION_SPEC section 10.2.
//
// The fixtures live in conformance/fixtures/encrypted-format/ at the zone root, and that
// directory's README.md defines the inputs and the content rendering. Each port writes its own
// pair. The checks here read both pairs, the Swift pair and the Rust pair, so a difference in the
// file format, the key check or the content fails this suite.
//
// Every check runs on a temporary copy of the committed file, never on the file itself. A missing
// fixture fails its check; it never skips. Only the generator writes into the fixture directory,
// and it runs only with ESTATE_ENCRYPTION_WRITE_FIXTURES=1.
//
// The generator is EncryptedFormatFixtureGeneration.swift. The fixture root and the inputs
// reader are in fixtureRoot.swift, in this folder, because the root is found by #filePath.
//
// Default lane, run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption
//
// Regenerate the Swift pair (the generator is not part of the default lane):
//
//   ESTATE_ENCRYPTION_WRITE_FIXTURES=1 make test-one DIR=packages/libs/EstateEncryption \
//     SWIFT_TEST_ARGS="--filter EncryptedFormatFixtureGeneration"
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail.

import EstateEncryption
import EstateEncryptionTestSupport
import Foundation
import SQLCipher
import Testing

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

private let g7TamperOffset = 6144

/// The two ports whose fixture pairs this suite reads. The raw value is the directory name.
enum FixtureProducer: String, CaseIterable, Sendable {
    case swift
    case rust
}

/// The two files each port writes: an encrypted estate and an encrypted export copy.
enum FixtureKind: String, CaseIterable, Sendable {
    case estate
    case export
}

/// The committed file for one port and one kind.
private func fixtureURL(_ producer: FixtureProducer, _ kind: FixtureKind) -> URL {
    fixtureRoot
        .appendingPathComponent(producer.rawValue, isDirectory: true)
        .appendingPathComponent("\(kind.rawValue).sqlite")
}

/// Copies the committed file for `producer` and `kind` into `work` and returns the copy. A
/// missing fixture fails the calling check here, and the message says how to write it.
private func temporaryCopy(_ producer: FixtureProducer, _ kind: FixtureKind, in work: URL) throws -> URL {
    let fixture = fixtureURL(producer, kind)
    try #require(
        FileManager.default.fileExists(atPath: fixture.path),
        "missing fixture \(producer.rawValue)/\(kind.rawValue).sqlite: write it with the generator (see README.md in the fixture directory)")
    let copy = work.appendingPathComponent("copy.sqlite")
    try FileManager.default.copyItem(at: fixture, to: copy)
    return copy
}

private func tamperedIntegrityError(_ producer: FixtureProducer, _ kind: FixtureKind, keyHex: String) throws -> (any Error)? {
    let work = try makeScratchDirectory()
    defer { try? FileManager.default.removeItem(at: work) }
    let copy = try temporaryCopy(producer, kind, in: work)
    var bytes = try Data(contentsOf: copy)
    try #require(bytes.count > g7TamperOffset, "the file is shorter than the tamper offset")
    bytes[g7TamperOffset] ^= 0x01
    try bytes.write(to: copy)
    return thrownError { try Migrator.assertIntegrity(atPath: copy.path, keyHex: keyHex) }
}

/// The fixture gate. Every check takes a producer and a kind, so the Swift suite reads the Rust
/// pair and the Swift pair alike. Each check runs on a temporary copy of the committed file.
@Suite("Encrypted-format fixture gate (contract G1 to G8)")
struct EncryptedFormatFixtureTests {

    /// G1. The first 16 bytes are not the plaintext header `SQLite format 3` followed by NUL, and
    /// the classifier reads the file as ciphertext.
    @Test(
        "G1: the header is not the plaintext SQLite header, and the file classifies as ciphertext",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g01HeaderIsCiphertext(producer: FixtureProducer, kind: FixtureKind) throws {
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        let bytes = try Data(contentsOf: copy)
        try #require(bytes.count >= 16, "the file is shorter than its 16-byte header")
        let plaintextHeader = Array("SQLite format 3".utf8) + [0]
        #expect(
            Array(bytes.prefix(16)) != plaintextHeader,
            "\(producer.rawValue)/\(kind.rawValue) starts with the plaintext SQLite header")
        #expect(
            Migrator.detectEstateFileState(at: copy) == .ciphertext,
            "\(producer.rawValue)/\(kind.rawValue) did not classify as ciphertext")
    }

    /// G2. `assertIntegrity` passes with the fixture key. The key check also confirms that
    /// `key.hex` decodes to the key the migrator derives from it.
    @Test(
        "G2: assertIntegrity passes with the fixture key",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g02IntegrityPasses(producer: FixtureProducer, kind: FixtureKind) throws {
        let inputs = try loadInputs()
        #expect(
            Migrator.keyHex(inputs.key) == inputs.keyHexText,
            "key.hex does not decode to the key it names")
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        try Migrator.assertIntegrity(atPath: copy.path, keyHex: inputs.keyHexText)
    }

    /// G3. `verifyEncryptedCopy`, with the source built from `source.sql` as the original, returns
    /// the counts the source holds: 5 drawers, 3 facts, 4 tunnels and 5 trace rows.
    @Test(
        "G3: verifyEncryptedCopy returns drawers 5, kg_facts 3, tunnels 4, recall_trace 5",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g03VerifyCountsMatch(producer: FixtureProducer, kind: FixtureKind) throws {
        let inputs = try loadInputs()
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        let source = work.appendingPathComponent("source.sqlite")
        try buildSource(at: source, sourceSQL: inputs.sourceSQL)

        let counts = try Migrator.verifyEncryptedCopy(
            original: source, encryptedCopy: copy, key: inputs.key)
        #expect(counts.drawers == 5, "drawers: \(counts.drawers)")
        #expect(counts.kgFacts == 3, "kg_facts: \(counts.kgFacts)")
        #expect(counts.tunnels == 4, "tunnels: \(counts.tunnels)")
        #expect(counts.recallTraces == 5, "recall_trace: \(counts.recallTraces)")
    }

    /// G4. The table counts of the fixture equal those of the source and equal the pinned counts,
    /// and the schema objects of both are the index, the trigger and the view, in that order.
    /// `sqlite_%` tables are excluded by `allTableCounts`, so `sqlite_sequence` is not counted.
    @Test(
        "G4: table counts and schema objects match the source and the pinned values",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g04CountsAndSchemaMatch(producer: FixtureProducer, kind: FixtureKind) throws {
        let inputs = try loadInputs()
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        let source = work.appendingPathComponent("source.sqlite")
        try buildSource(at: source, sourceSQL: inputs.sourceSQL)

        let pinnedCounts: [Migrator.TableName: Int] = [
            "drawers": 5, "kg_facts": 3, "recall_trace": 5, "tunnels": 4,
        ]
        let pinnedSchema = ["index:drawers_by_wing", "trigger:drawers_trace", "view:heavy_drawers"]

        let fixtureCounts = try Migrator.allTableCounts(atPath: copy.path, keyHex: inputs.keyHexText)
        let sourceCounts = try Migrator.allTableCounts(atPath: source.path)
        #expect(fixtureCounts == sourceCounts, "fixture counts \(fixtureCounts) differ from source \(sourceCounts)")
        #expect(fixtureCounts == pinnedCounts, "fixture counts \(fixtureCounts) differ from the pinned counts")

        let fixtureSchema = try Migrator.schemaObjects(atPath: copy.path, keyHex: inputs.keyHexText)
        let sourceSchema = try Migrator.schemaObjects(atPath: source.path)
        #expect(fixtureSchema == sourceSchema, "fixture schema \(fixtureSchema) differs from source \(sourceSchema)")
        #expect(fixtureSchema == pinnedSchema, "fixture schema \(fixtureSchema) differs from the pinned schema")
    }

    /// G5. The content check. The plaintext source renders to `expected-content.txt`, and so does
    /// the fixture, opened with the key. Both comparisons are byte for byte.
    @Test(
        "G5: the content renders byte for byte to expected-content.txt, for the source and the fixture",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g05ContentRendersToExpected(producer: FixtureProducer, kind: FixtureKind) throws {
        let inputs = try loadInputs()
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        let source = work.appendingPathComponent("source.sqlite")
        try buildSource(at: source, sourceSQL: inputs.sourceSQL)

        let renderedSource = try renderSource(source, queries: inputs.queries)
        #expect(
            Data(renderedSource.utf8) == inputs.expectedContent,
            "the plaintext source does not render to expected-content.txt")

        let db = try Migrator.openRaw(path: copy.path, keyHex: inputs.keyHexText)
        defer { sqlite3_close_v2(db) }
        let renderedFixture = try renderContent(db: db, queries: inputs.queries)
        #expect(
            Data(renderedFixture.utf8) == inputs.expectedContent,
            "\(producer.rawValue)/\(kind.rawValue) does not render to expected-content.txt")
    }

    /// G6. A wrong key, 32 bytes of 0xff, is refused by `verifyEncryptedCopy` with the exact error:
    /// the `integrity_check` step, with SQLite's `file is not a database`. The description text is
    /// pinned too, since the user reads it.
    @Test(
        "G6: a wrong key is refused with integrity_check, file is not a database",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g06WrongKeyIsRefused(producer: FixtureProducer, kind: FixtureKind) throws {
        let inputs = try loadInputs()
        let work = try makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: work) }
        let copy = try temporaryCopy(producer, kind, in: work)
        let source = work.appendingPathComponent("source.sqlite")
        try buildSource(at: source, sourceSQL: inputs.sourceSQL)

        let wrongKey = Data(repeating: 0xff, count: 32)
        let expected = MigrationError.sqlite(step: "integrity_check", detail: "file is not a database")
        let thrown = thrownError {
            _ = try Migrator.verifyEncryptedCopy(original: source, encryptedCopy: copy, key: wrongKey)
        }
        #expect(
            (thrown as? MigrationError) == expected,
            "the wrong key was refused with \(String(describing: thrown))")
        #expect(
            (thrown as? MigrationError)?.description
                == "estate encryption integrity_check failed: file is not a database",
            "the description was \(String(describing: (thrown as? MigrationError)?.description))")
    }

    @Test("G7: a one-byte tamper on page 2 is refused at integrity_check, with one engine detail for all four fixtures")
    func g07TamperIsRefused() throws {
        let inputs = try loadInputs()
        var details: [(fixture: String, detail: String)] = []
        for producer in FixtureProducer.allCases {
            for kind in FixtureKind.allCases {
                let fixture = "\(producer.rawValue)/\(kind.rawValue)"
                let thrown = try tamperedIntegrityError(producer, kind, keyHex: inputs.keyHexText)
                guard case let .sqlite(step, detail)? = thrown as? MigrationError, step == "integrity_check" else {
                    Issue.record(
                        "G7: the tamper on \(fixture) was not refused with sqlite at integrity_check: \(String(describing: thrown))")
                    continue
                }
                #expect(
                    !detail.isEmpty && detail != "no result rows" && !detail.hasPrefix("\""),
                    "G7: the detail for \(fixture) is not an engine message: \"\(detail)\"")
                details.append((fixture, detail))
            }
        }
        #expect(
            Set(details.map(\.detail)).count == 1,
            "G7: the details differ: \(details.map { "\($0.fixture): \"\($0.detail)\"" }.joined(separator: ", "))")
    }

    /// G8. Each of the four fixture files exists and is under 65536 bytes. A missing file fails
    /// here rather than skipping, so an unwritten pair cannot pass the gate.
    @Test(
        "G8: the fixture file exists and is under 65536 bytes",
        arguments: FixtureProducer.allCases, FixtureKind.allCases)
    func g08FixtureIsPresentAndSmall(producer: FixtureProducer, kind: FixtureKind) throws {
        let fixture = fixtureURL(producer, kind)
        try #require(
            FileManager.default.fileExists(atPath: fixture.path),
            "missing fixture \(producer.rawValue)/\(kind.rawValue).sqlite: write it with the generator")
        let size = try Data(contentsOf: fixture).count
        #expect(size < 65536, "\(producer.rawValue)/\(kind.rawValue).sqlite is \(size) bytes")
    }
}
