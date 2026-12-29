// DoubleQuotedStringsOffSchemaFixtures.swift
// DoubleQuotedStringsOffTests setup: the probe key and the three schemas the tests open.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

extension DoubleQuotedStringsOffTests {

    /// Key for the keyed open: 32 bytes as 64 hex characters, the form
    /// `SQLCipherRawKey.literal(forKeyHex:)` accepts.
    static let probeKeyHex = String(repeating: "0123456789abcdef", count: 4)

    /// `drawers` declares `legacy`. Test 1 drops that column physically and keeps
    /// the declaration.
    static let inventoryWithLegacy = SchemaDeclaration(
        kitID: "DQSOffInventory", version: 1,
        tables: [
            TableDeclaration(name: "drawers", columns: [.uuid("id"), .text("name"), .text("legacy")],
                             primaryKey: ["id"]),
        ]
    )

    /// `things` has a uuid key and a name. Tests 2, 4 and 5 use it.
    static let thingsSchema = SchemaDeclaration(
        kitID: "DQSOffThings", version: 1,
        tables: [TableDeclaration(name: "things", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])]
    )
}
