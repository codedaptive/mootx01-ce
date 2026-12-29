import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension SQLiteKitIDValidationTests {

    static let invalidKitIDs = [
        "", "cafe\u{0301}", "caf\u{00e9}", "has space", "\u{0000}", "\u{001f}", "\u{007f}", "\u{03bb}", "\u{1f680}",
        " PlainKit", "PlainKit ",
    ]

    static let validKitIDs = [
        "PlainKit", "!", "~", "!kit:.-_/~'\"[]",
        String(decoding: Array(UInt8(0x21)...UInt8(0x7E)), as: UTF8.self),
    ]

    static let populatedKits = ["OldKit", "Bystander", "NewKit"]

    static let renameKits = ["OldKit", "Bystander", "NewKit", "FreshNew", "NoSuchKit"]

    static let refusedTables = ["drawers", "kit_id_refused_probe"]

    static let drawersBase = TableDeclaration(
        name: "drawers", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    static let drawersChanged = TableDeclaration(
        name: "drawers", columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true)], primaryKey: ["id"])

    static let refusedWide = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    static let refusedNarrow = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id")], primaryKey: ["id"])

}
