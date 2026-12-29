// CipherStatusCheckTests.swift
//
// The keyed-open cipher check (ruling R-245), test vectors V1 to V8 labelled in this
// header (the rules are SPEC § 5.0, § 5.1 step 8, § 6 and § 7); V9 and V10, the keying failure
// detail, are in CipherKeyingFailureTests.swift. The Rust port carries each test
// under the snake_case form of its Swift name (R-14 twins) and keeps the same vector id in each
// doc comment.
//
// A keyed open must prove the cipher is on before any write. After `PRAGMA key` (or the export's
// `ATTACH ... AS encrypted KEY`), `PRAGMA <schema>.cipher_status` must answer the text `1`. Any other
// answer means a write would land as plaintext, so the open is refused before any write with
// `cipherInactive(schema:)`.
//
// The decision. `checkCipherStatus(_:schema:)` is the one place the rule lives: it passes only for the
// exact text "1". Nil (no row, or a NULL), "0", "", " 1", "01" and "true" all refuse (V1, V2). The
// message of the refusal is pinned byte for byte (V3).
//
// The live query. `requireCipherActive(_:schema:)` runs the pragma on a connection. A fresh keyed
// connection passes (V4). An unkeyed connection answers "0" and is refused (V5).
//
// The wiring. The real engine always answers "1" after a good key, so the refusal sites are driven
// through the `cipherStatusOverride` seam, which makes `requireCipherActive` decide on a given status
// instead of the pragma. With the seam at "0", `openRaw` with a valid key throws and leaves no page
// and no sibling behind (V6), and `exportEncryptedCopy` throws for the `encrypted` schema, removes
// what it created and leaves the source bytes as they were (V7). With the seam at "1" the same
// `openRaw` succeeds, so the seam is the only thing that changed between V6 and V8 (V8).
//
//
// Default lane and key-file lane: unfenced. Run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// Runs `body` with the `cipherStatusOverride` seam set to `status`, so `requireCipherActive` decides
/// on that value instead of querying the pragma. `nil` stands for a statement that gave no row or a
/// NULL. The seam is a task-local value: it holds only inside `body` and is restored on every exit.
private func withCipherStatus<T>(_ status: String?, _ body: () throws -> T) rethrows -> T {
    try Migrator.$cipherStatusOverride.withValue(.init(status: status), operation: body)
}

/// The refusal every `cipherInactive` vector expects for `schema`.
private func inactive(_ schema: String) -> MigrationError {
    .cipherInactive(schema: schema)
}

/// The statuses `checkCipherStatus` must refuse (V2): a statement that gave no row or a NULL, the
/// text "0", the empty text, and three texts that merely look like "1".
private let refusedStatuses: [String?] = [nil, "0", "", " 1", "01", "true"]

/// The pure decision, its message, the live query, and the two refusal sites.
@Suite("Keyed-open cipher check")
struct CipherStatusCheckTests {

    /// V1. The text "1" is the one status that passes.
    @Test func theStatusOneTextPasses() throws {
        try Migrator.checkCipherStatus("1", schema: "main")
    }

    /// V2. Every other status refuses with `cipherInactive` for the schema it was given. The cases
    /// include a space or a leading zero around the digit, so a check that trims or parses the
    /// text as a number would pass them and fail here.
    @Test(arguments: refusedStatuses)
    func anyStatusOtherThanTheExactTextOneIsRefused(status: String?) {
        let thrown = thrownBy { try Migrator.checkCipherStatus(status, schema: "main") }
        #expect(
            thrown as? MigrationError == inactive("main"),
            "status \(String(describing: status)): thrown \(describeThrown(thrown))")
    }

    /// V3. The message of `cipherInactive(schema: "main")` is the contract text, byte for byte. It
    /// names the schema and the consequence, and it carries no key byte because it carries no key.
    @Test func theCipherInactiveMessageIsTheContractText() {
        let expected =
            "the cipher is not active on schema main after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write"
        #expect(inactive("main").description == expected)
    }

    /// V3, schema escape. The schema name passes through `escapedForDisplay` in the message, so a control
    /// character in it cannot break the line, and the refusal still holds the schema as given. Not a separate
    /// vector in the contract; SPEC § 6 and § 7.1 state the escape.
    @Test func theMessageEscapesTheSchemaName() {
        let refusal = inactive("ma\nin")
        #expect(
            refusal.description
                == "the cipher is not active on schema ma\\u{000A}in after keying: PRAGMA cipher_status did not return 1, so a write would be plaintext; the open was refused before any write",
            "message: \(refusal.description)")
        let thrown = thrownBy { try Migrator.checkCipherStatus("0", schema: "ma\nin") }
        #expect(thrown as? MigrationError == refusal, "thrown: \(describeThrown(thrown))")
    }

    /// V4. A fresh database opened with a valid 64-hex key reports an active cipher: the real
    /// engine answers "1" and `requireCipherActive` returns without throwing. `openRaw` runs the
    /// same check, so this also shows a good key is not refused.
    @Test func aFreshKeyedConnectionPassesTheLiveCheck() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("keyed.sqlite").path
        let keyHex = Migrator.keyHex(Data(repeating: 7, count: 32))

        let db = try Migrator.openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(db) }

        let thrown = thrownBy { try Migrator.requireCipherActive(db, schema: "main") }
        #expect(thrown == nil, "a keyed connection was refused: \(describeThrown(thrown))")
    }

    /// V5. An unkeyed connection has no cipher on: the real engine answers "0", so
    /// `requireCipherActive` throws `cipherInactive(schema: "main")`. This is the live query
    /// reaching the refusal, with no seam set.
    @Test func anUnkeyedConnectionIsRefusedByTheLiveCheck() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("unkeyed.sqlite").path

        let db = try Migrator.openRaw(path: path)
        defer { sqlite3_close_v2(db) }

        let thrown = thrownBy { try Migrator.requireCipherActive(db, schema: "main") }
        #expect(thrown as? MigrationError == inactive("main"), "thrown: \(describeThrown(thrown))")
    }

    /// V6. With the seam at "0", `openRaw` with a valid key throws `cipherInactive(schema: "main")`
    /// right after keying. Nothing was written: the path is absent or zero bytes, and no `-wal` or
    /// `-journal` sibling exists.
    @Test func openRawRefusesAndWritesNothingWhenTheCipherReportsInactive() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("refused.sqlite").path
        let keyHex = Migrator.keyHex(Data(repeating: 7, count: 32))
        #expect(!FileManager.default.fileExists(atPath: path), "test premise: the path starts absent")

        let thrown = withCipherStatus("0") {
            thrownBy {
                let db = try Migrator.openRaw(path: path, keyHex: keyHex)
                sqlite3_close_v2(db)
            }
        }
        #expect(thrown as? MigrationError == inactive("main"), "thrown: \(describeThrown(thrown))")

        let size = byteCount(atPath: path)
        #expect(size == nil || size == 0, "a refused open left \(size ?? -1) bytes at \(path)")
        for suffix in ["-wal", "-journal"] {
            #expect(
                !FileManager.default.fileExists(atPath: path + suffix),
                "a refused open left \(path + suffix)")
        }
    }

    /// V7. With the seam at "0", `exportEncryptedCopy` throws `cipherInactive(schema: "encrypted")`
    /// after the ATTACH. The destination and its `-wal`, `-shm` and `-journal` siblings are absent,
    /// because the export's cleanup removed what it created. The source file holds the bytes it held
    /// before the call, so no plaintext was moved and the source was not touched.
    @Test func exportRefusesAndLeavesNothingWhenTheEncryptedSchemaReportsInactive() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = dir.appendingPathComponent("source.sqlite")
        let seed = try Migrator.openRaw(path: source.path)
        try Migrator.exec(
            seed,
            sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1); INSERT INTO t VALUES (2); INSERT INTO t VALUES (3);",
            step: "seed")
        sqlite3_close_v2(seed)
        let destination = dir.appendingPathComponent("encrypted.sqlite")
        let key = Data(repeating: 0x42, count: 32)
        let sourceBefore = try Data(contentsOf: source)
        #expect(!sourceBefore.isEmpty, "test premise: the source holds a database")
        #expect(
            Migrator.detectEstateFileState(at: source) == .plaintext,
            "test premise: the source is plaintext")

        let thrown = withCipherStatus("0") {
            thrownBy { try Migrator.exportEncryptedCopy(from: source, to: destination, key: key) }
        }
        #expect(thrown as? MigrationError == inactive("encrypted"), "thrown: \(describeThrown(thrown))")

        for suffix in ["", "-wal", "-shm", "-journal"] {
            let path = destination.path + suffix
            #expect(
                !FileManager.default.fileExists(atPath: path),
                "a refused export left \(path)")
        }
        let sourceAfter = try Data(contentsOf: source)
        #expect(sourceAfter == sourceBefore, "the refused export changed the source file")
    }

    /// V8. With the seam at "1", the `openRaw` call that V6 refuses succeeds: same path shape, same
    /// valid key. So the seam value is the only thing that changed between the two. The connection is
    /// usable: it takes a write, and the file then reads as ciphertext.
    @Test func openRawKeyedSucceedsWhenTheCipherReportsActive() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("accepted.sqlite")
        let keyHex = Migrator.keyHex(Data(repeating: 7, count: 32))

        let db = try withCipherStatus("1") { try Migrator.openRaw(path: url.path, keyHex: keyHex) }
        defer { sqlite3_close_v2(db) }
        try Migrator.exec(
            db, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);", step: "write")
        #expect(
            Migrator.detectEstateFileState(at: url) == .ciphertext,
            "a keyed open with an active cipher must write ciphertext")
    }

    /// V8, seam direction. With the seam at "1", the query is skipped and the seam decides, so an unkeyed
    /// connection (which the live engine answers "0", V5) passes. This proves the seam replaces the query
    /// rather than adding to it. Not a separate vector in the contract; the seam (Swift `cipherStatusOverride`,
    /// INTERFACE Seams) skips the query.
    @Test func theSeamAtOneDecidesWithoutRunningTheQuery() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try Migrator.openRaw(path: dir.appendingPathComponent("v8-skip.sqlite").path)
        defer { sqlite3_close_v2(db) }

        let live = thrownBy { try Migrator.requireCipherActive(db, schema: "main") }
        #expect(live as? MigrationError == inactive("main"), "live query: \(describeThrown(live))")

        let underSeam = thrownBy {
            try withCipherStatus("1") { try Migrator.requireCipherActive(db, schema: "main") }
        }
        #expect(underSeam == nil, "under the seam: \(describeThrown(underSeam))")

        // The seam is restored on return: the live answer is back.
        let restored = thrownBy { try Migrator.requireCipherActive(db, schema: "main") }
        #expect(restored as? MigrationError == inactive("main"), "after the seam: \(describeThrown(restored))")
    }
}
