// SSCFactsColumnCryptoTests+ProtectedColumnMap.swift
// ProtectedColumnMapCoverageTests: coverage asserted per table, driven off the protected-column map.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

/// Coverage asserted per TABLE, driven off the map itself.
///
/// The sibling suite SSCFactsColumnCryptoTests pins the seam's behaviour for the columns that
/// exist today. This one pins the property that has to hold for every entry
/// the map will ever carry: whatever is listed is sealed on write, opened on
/// read, refused as plaintext by the guard, and untouched outside Mode 2.
@Suite(.persistenceScratchDirectory)
struct ProtectedColumnMapCoverageTests {

    // MARK: - The map is non-empty

    /// A map that emptied itself would make every parameterised case below
    /// vacuous — zero arguments is zero assertions, and the suite would go
    /// green while protecting nothing.
    @Test("the protected-column map is not empty")
    func mapIsNotEmpty() {
        #expect(!mappedTables.isEmpty)
        for table in mappedTables {
            #expect(!rowCryptoProtectedColumns(for: table).isEmpty,
                    "table '\(table)' is mapped but declares no protected columns")
        }
    }

    // MARK: - Every mapped table seals

    @Test("every mapped table seals all of its protected columns and stamps keyID",
          arguments: mappedTables)
    func everyMappedTableSeals(table: String) throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        var values: [String: TypedValue] = ["id": .text("row-1")]
        for column in rowCryptoProtectedColumns(for: table) {
            values[column] = .text(plaintext(for: column))
        }

        let sealed = try encryptedForWrite(values, table: table, config: config)

        for column in rowCryptoProtectedColumns(for: table) {
            guard case .blob = sealed[column] else {
                Issue.record("\(table).\(column) was not sealed"); return
            }
        }
        #expect(sealed["keyID"] == .text(config.keyIdentifier!))
        // The unprotected column rides through untouched.
        #expect(sealed["id"] == .text("row-1"))
    }

    @Test("every mapped table round-trips its protected columns back to text",
          arguments: mappedTables)
    func everyMappedTableRoundTrips(table: String) throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        var values: [String: TypedValue] = ["id": .text("row-1")]
        for column in rowCryptoProtectedColumns(for: table) {
            values[column] = .text(plaintext(for: column))
        }

        let opened = try decryptedForRead(
            try encryptedForWrite(values, table: table, config: config),
            table: table, config: config)

        for column in rowCryptoProtectedColumns(for: table) {
            #expect(opened[column] == .text(plaintext(for: column)),
                    "\(table).\(column) did not round-trip")
        }
    }

    /// The at-rest assertion, made on the RAW FILE BYTES and cross-checked
    /// through a second connection opened in Plaintext mode.
    ///
    /// Two assertions, because neither alone is sufficient. Reading through the
    /// encrypting handle would prove only that the round-trip works, never that
    /// the bytes on disk are ciphertext — hence the Plaintext connection, which
    /// checks the stored value is a blob rather than text. But a blob check is
    /// itself weak: the envelope carries no magic or version byte, so plaintext
    /// written as a blob would satisfy it. Only grepping the file for the
    /// plaintext marker rules that out, which makes the byte grep the primary
    /// assertion.
    @Test("a write through storage leaves ciphertext at rest for every mapped table",
          arguments: mappedTables)
    func everyMappedTableIsCiphertextAtRest(table: String) async throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let url = freshDBURL()

        let storage = try makeStorage(config, at: url)
        try await storage.open(schema: schema(for: table))

        var values: [String: TypedValue] = ["id": .text("row-1")]
        for column in rowCryptoProtectedColumns(for: table) {
            values[column] = .text(plaintext(for: column))
        }
        _ = try await storage.rowStore.insert(table: table, values: values)

        // Cross-check through a Plaintext connection: the stored value must be
        // a blob, not text. Recorded as an expectation rather than a guarded
        // early return, so a failure here cannot mask the byte grep below.
        let rawStorage = try makeStorage(.plaintext, at: url)
        try await rawStorage.open(schema: schema(for: table))
        let raw = try await rawStorage.rowStore.query(
            table: table,
            where: .eq(Column(table: table, name: "id"), .text("row-1")))
        for column in rowCryptoProtectedColumns(for: table) {
            if case .blob = raw.first?[column] {} else {
                Issue.record("\(table).\(column) is not stored as a blob at rest")
            }
        }

        // THE PRIMARY ASSERTION. A blob check alone is not enough: the envelope
        // carries no magic or version byte, so plaintext written as a blob
        // would satisfy it. Only the absence of the marker in the file's bytes
        // proves the value was encrypted. Close both handles first — under WAL
        // the row may still be in the -wal sidecar rather than the main file;
        // the sidecars are scanned regardless, since a marker in any of them is
        // plaintext on disk just the same.
        await storage.close()
        await rawStorage.close()

        var bytes = try Data(contentsOf: url)
        for sidecar in ["-wal", "-shm"] {
            if let extra = try? Data(contentsOf: URL(fileURLWithPath: url.path + sidecar)) {
                bytes.append(extra)
            }
        }
        for column in rowCryptoProtectedColumns(for: table) {
            let marker = Data(plaintext(for: column).utf8)
            #expect(bytes.range(of: marker) == nil,
                    "\(table).\(column) is plaintext at rest on a RowEncryption estate")
        }
    }

    // MARK: - The guard covers every mapped table

    @Test("the invariant guard refuses plaintext in any protected column of any mapped table",
          arguments: mappedTables)
    func guardFiresForEveryMappedTable(table: String) throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        // One case per protected column: a guard that only checked the first
        // column of the list would pass a whole-row test.
        for column in rowCryptoProtectedColumns(for: table) {
            let values: [String: TypedValue] = [
                "id": .text("row-1"),
                column: .text(plaintext(for: column)),
                // A keyID present alongside plaintext proves nothing — the
                // guard tests the VALUE'S TYPE. This is the decrypt-then-copy
                // shape that would put cleartext on disk.
                "keyID": .text(config.keyIdentifier!),
            ]
            #expect(throws: StorageError.self, "guard did not fire for \(table).\(column)") {
                try assertContentKeyIDInvariant(values, table: table, config: config)
            }
        }
    }

    // MARK: - Modes 1 and 3 are pass-throughs

    @Test("Plaintext and FullDatabase pass every mapped table through untouched",
          arguments: mappedTables)
    func nonRowCryptoModesPassThrough(table: String) throws {
        // Mode 3 encrypts the whole file at the connection layer, so the
        // per-row seam must be as inert for it as it is for Mode 1.
        for config in [EstateEncryptionConfig.plaintext, EstateEncryptionConfig(.fullDatabase)] {
            var values: [String: TypedValue] = ["id": .text("row-1")]
            for column in rowCryptoProtectedColumns(for: table) {
                values[column] = .text(plaintext(for: column))
            }

            let out = try encryptedForWrite(values, table: table, config: config)
            for column in rowCryptoProtectedColumns(for: table) {
                #expect(out[column] == .text(plaintext(for: column)),
                        "\(table).\(column) was altered outside RowEncryption")
            }
            #expect(out["keyID"] == nil, "keyID stamped outside RowEncryption on \(table)")

            // And the guard must not fire, or Mode 1 writes would start failing.
            #expect(throws: Never.self) {
                try assertContentKeyIDInvariant(values, table: table, config: config)
            }
        }
    }

    // MARK: - Narrowing guard

    /// Guards against a map that silently loses coverage.
    ///
    /// The cases above are parameterised over the map and so cannot catch a
    /// removal; this test pins the floor independently of the map. Dropping
    /// `ssc_facts` or `subject` from the map makes it fail.
    @Test("drawers keeps all three protected columns — the map cannot narrow silently")
    func mapDoesNotNarrow() {
        let drawers = Set(rowCryptoProtectedColumns(for: "drawers"))
        for required in ["content", "ssc_facts", "subject"] {
            #expect(drawers.contains(required),
                    "drawers.\(required) was dropped from the protected-column map")
        }
    }

    /// The estate preferences table holds user settings, including the Jev
    /// judge's API key, in `value`: on a row-encryption estate that column
    /// must stay sealed. Stated independently of the map, as above.
    @Test("estate_preferences keeps value protected and leaves its key and date plaintext")
    func estatePreferencesValueStaysProtected() {
        #expect(rowCryptoProtectedColumns(for: "estate_preferences") == ["value"])
    }

    /// `kg_facts` is the standing proof that the map's exclusions are load
    /// bearing, not incidental: it declares a `subject` column but has no
    /// `keyID` column, so a by-name seam would stamp a column that does not
    /// exist and encrypt a key that `idx_kg_facts_subject` probes for
    /// equality. It must never acquire a map entry.
    @Test("kg_facts is not in the protected map and is never intercepted")
    func kgFactsStaysOutOfTheMap() throws {
        #expect(!mappedTables.contains("kg_facts"))
        #expect(rowCryptoProtectedColumns(for: "kg_facts").isEmpty)

        let config = EstateEncryptionConfig(.rowEncryption)
        let values: [String: TypedValue] = [
            "id": .text("f1"),
            "subject": .text("Ada Lovelace"),
            "predicate": .text("wrote"),
            "object": .text("Note G"),
        ]
        let out = try encryptedForWrite(values, table: "kg_facts", config: config)
        #expect(out == values, "kg_facts was altered by the seam")
        #expect(out["keyID"] == nil, "kg_facts gained a keyID it has no column for")
    }

    /// Dataset tables (`ds_<uuid>`) take their column names from the caller,
    /// so a dataset may legitimately carry a column named `content`. They have
    /// no `keyID` column, so interception would fail the write outright. This
    /// pins the unmapped-table pass-through that keeps such a write legal.
    @Test("a dataset table carrying a protected-looking column is not intercepted")
    func datasetTableIsNotIntercepted() throws {
        let config = EstateEncryptionConfig(.rowEncryption)
        let table = datasetTableName(UUID())
        let values: [String: TypedValue] = [
            "id": .text("r1"),
            "content": .text("a user-defined column that merely shares the name"),
        ]
        let out = try encryptedForWrite(values, table: table, config: config)
        #expect(out == values, "dataset table \(table) was intercepted by the seam")
        #expect(out["keyID"] == nil, "dataset table gained a keyID it has no column for")
        #expect(throws: Never.self) {
            try assertContentKeyIDInvariant(values, table: table, config: config)
        }
    }
}
