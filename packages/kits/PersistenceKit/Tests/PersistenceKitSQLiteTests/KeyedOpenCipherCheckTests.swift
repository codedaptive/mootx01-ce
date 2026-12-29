// KeyedOpenCipherCheckTests.swift
//
// The keyed-open cipher check (K-333), Swift port. After every keying, the
// connection reads `PRAGMA [schema.]cipher_status` through EstateEncryption's
// `requireCipherActive` before any write, and refuses unless the answer is
// exactly "1". SQLCipher can record a failed first initialisation as a
// successful `PRAGMA key` with no codec, so the key succeeding proves nothing:
// without the check the file is written as plaintext.
//
// Shared vector ids and names (Rust uses the snake_case of each shared Swift
// name in rust/tests/keyed_open_cipher_check_tests.rs):
//   V1  v1KeyedOpenIsRefusedBeforeAnyWrite                      both ports
//   V2  v2ShardWriterIsRefusedBeforeAnyWrite                    both ports
//   V3  v3ReopenAfterMaintenanceIsRefusedAndStaysClosed          Swift only
//   V4  v4ShardAttachIsRefusedAndTheShardIsDetached              both ports
//   V5  v5KeyedOpenSucceedsUnderCipherStatusOne                 both ports
//   V6  v6PlaintextOpenMakesNoCipherCheck                       both ports
//   V7  apply_install_encryption_to_conn_with_backup            Rust only
//   V8  attach_with_install_key                                Rust only
//   V9  v9FailedCipherStatusQueryRefusalCarriesTheResultCodes   both ports
// V3 has no Rust twin because Rust has no reopen path. V7 and V8 cover Rust
// raw helpers with no corresponding Swift PersistenceKit entry points.
//
// Swift V1-V6 use `EstateEncryptionMigrator.$cipherStatusOverride`, a task-local
// that bypasses the query: V1-V4 force status "0" (cipher-inactive refusals whose
// text names the schema); V5 forces "1" (keyed open succeeds as ciphertext);
// V6 forces "0" but the plaintext path makes no cipher check. Each public call
// runs on the test's task with no other transaction open, so the task-local
// reaches the write path. V1/V2 leave no page or WAL; V3 stays closed after the
// refused reopen; V4 leaves rows unchanged and detaches the refused shard.
//
// The Rust refusal twins instead use a SQLite authorizer denying
// `PRAGMA cipher_status` (the failed-query path): EstateEncryption's Rust
// cipher-status override is #[cfg(test)] inside that crate, unavailable to
// PersistenceKit. The SQLite initialisation seam is a different seam, reached from
// Swift through PersistenceKitSQLiteTestSupport.
// These pairs share the entry point and outcome (refused before any write),
// not the trigger. V9 uses a marker-scoped authorizer in both ports, without
// the Swift task-local override, to pin the failed-query refusal and codes.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

@Suite("Keyed open cipher check (K-333)", .persistenceScratchDirectory)
struct KeyedOpenCipherCheckTests {

    // MARK: - V1 open

    /// V1. A keyed open of a new estate under cipher_status "0" is refused by
    /// `SQLiteStorage.init` before any write.
    @Test func v1KeyedOpenIsRefusedBeforeAnyWrite() async throws {
        let dir = try PersistenceScratchDirectory.directory("v1-open")
        let url = dir.appendingPathComponent("estate.sqlite")
        let config = keyedConfiguration(url)

        // Hold an unexpectedly successful connection through the sidecar check;
        // the storage's deinit would otherwise close it first.
        var opened: SQLiteStorage?
        let text = await backendErrorText("SQLiteStorage.init (keyed, new estate) under cipher_status \"0\"") {
            try await withCipherStatus("0") {
                opened = try SQLiteStorage(configuration: config)
            }
        }
        #expect(text?.contains("cipher") == true,
                "the refusal must name the cipher check; got \(text ?? "no refusal")")
        #expect(text?.contains("main") == true,
                "the refusal must name schema main; got \(text ?? "no refusal")")
        if let text {
            #expect(!text.contains(Self.keyHex), "the refusal must not carry the key")
        }
        #expect((fileBytes(url) ?? 0) == 0, "no estate page is written: the file is absent or empty")
        #expect(!FileManager.default.fileExists(atPath: url.path + "-wal"),
                "no WAL sidecar is created before the check passes")
        await opened?.close()
    }

    // MARK: - V2 shard writer

    /// V2. A keyed `SQLiteShard.init` under cipher_status "0" is refused. The
    /// name is claimed (zero bytes) at most; no shard page is written.
    @Test func v2ShardWriterIsRefusedBeforeAnyWrite() async throws {
        let dir = try PersistenceScratchDirectory.directory("v2-shard")
        let url = dir.appendingPathComponent("estate.shard.sqlite")
        let config = keyedConfiguration(dir.appendingPathComponent("estate.sqlite"))

        // Held past the checks for the same reason as V1: the sidecar check needs a live connection.
        var opened: SQLiteShard?
        let text = await backendErrorText("SQLiteShard.init (keyed) under cipher_status \"0\"") {
            try await withCipherStatus("0") {
                opened = try SQLiteShard(url: url, configuration: config)
            }
        }
        #expect(text?.contains("cipher") == true,
                "the refusal must name the cipher check; got \(text ?? "no refusal")")
        #expect(text?.contains("main") == true,
                "the refusal must name schema main; got \(text ?? "no refusal")")
        if let text {
            #expect(!text.contains(Self.keyHex), "the refusal must not carry the key")
        }
        #expect((fileBytes(url) ?? 0) == 0, "no shard page is written: the shard file is absent or empty")
        #expect(!FileManager.default.fileExists(atPath: url.path + "-wal"),
                "no WAL sidecar is created before the check passes")
        opened?.close()
    }

    // MARK: - V3 reopen

    /// V3. `performMaintenance` swaps in the compacted file and then reopens the
    /// connection. Under cipher_status "0" that reopen is refused, and the
    /// connection stays closed: the next read and the next write both fail, so
    /// nothing reaches the file.
    @Test func v3ReopenAfterMaintenanceIsRefusedAndStaysClosed() async throws {
        let dir = try PersistenceScratchDirectory.directory("v3-reopen")
        let estate = try SQLiteStorage(configuration: keyedConfiguration(dir.appendingPathComponent("estate.sqlite")))
        try await estate.open(schema: Self.schema)
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("estate")])

        let text = await backendErrorText("performMaintenance (reopen after the VACUUM swap) under cipher_status \"0\"") {
            try await withCipherStatus("0") {
                _ = try await estate.performMaintenance()
            }
        }
        #expect(text?.contains("cipher") == true,
                "the refusal must name the cipher check; got \(text ?? "no refusal")")
        #expect(text?.contains("main") == true,
                "the refusal must name schema main; got \(text ?? "no refusal")")
        if let text {
            #expect(!text.contains(Self.keyHex), "the refusal must not carry the key")
        }

        let readText = await backendErrorText("the next read after the refused reopen") {
            _ = try await Self.rowCount(estate)
        }
        #expect(readText?.contains("connection closed") == true,
                "the reopen closes the connection; the next read must fail on it; got \(readText ?? "no refusal")")

        let writeText = await backendErrorText("the next write after the refused reopen") {
            _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("b"), "val": .text("late")])
        }
        #expect(writeText?.contains("connection closed") == true,
                "no write may reach the file after the refused reopen; got \(writeText ?? "no refusal")")
        await estate.close()
    }
}
