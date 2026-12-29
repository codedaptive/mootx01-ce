// KeyedOpenCipherCheckTests+Controls.swift
// KeyedOpenCipherCheckTests: the V5 keyed and V6 plaintext controls.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import EstateEncryption

extension KeyedOpenCipherCheckTests {

    // MARK: - V5 keyed control

    /// V5 control. Under cipher_status "1" the keyed open succeeds, and the
    /// file on disk is ciphertext: the seam changes the check's answer, not the
    /// open.
    @Test func v5KeyedOpenSucceedsUnderCipherStatusOne() async throws {
        let dir = try PersistenceScratchDirectory.directory("v5-keyed")
        let url = dir.appendingPathComponent("estate.sqlite")
        let estate = try await withCipherStatus("1") {
            try SQLiteStorage(configuration: keyedConfiguration(url))
        }
        try await estate.open(schema: Self.schema)
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("estate")])
        await estate.close()

        let header = try Data(contentsOf: url).prefix(16)
        #expect(header.count == 16, "the keyed estate is written")
        #expect(header != Self.plaintextHeader, "the keyed estate is ciphertext, not plaintext SQLite")
    }

    // MARK: - V6 plaintext control

    /// V6 control. An unkeyed (plaintext) open under cipher_status "0" succeeds,
    /// so the check is not on the plaintext path.
    @Test func v6PlaintextOpenMakesNoCipherCheck() async throws {
        let dir = try PersistenceScratchDirectory.directory("v6-plain")
        let url = dir.appendingPathComponent("estate.sqlite")
        let config = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5))
        let estate = try await withCipherStatus("0") {
            try SQLiteStorage(configuration: config)
        }
        try await estate.open(schema: Self.schema)
        _ = try await estate.rowStore.insert(table: "items", values: ["id": .text("a"), "val": .text("plain")])
        await estate.close()

        #expect(try Data(contentsOf: url).prefix(16) == Self.plaintextHeader,
                "the unkeyed estate is written as plaintext SQLite, as before")
    }
}
