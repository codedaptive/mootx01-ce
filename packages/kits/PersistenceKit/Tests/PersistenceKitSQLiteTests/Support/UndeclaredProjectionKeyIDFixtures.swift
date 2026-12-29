// UndeclaredProjectionKeyIDFixtures.swift
// UndeclaredProjectionKeyIDTests setup: the `drawers` declaration and its schema.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

extension UndeclaredProjectionKeyIDTests {

    static let drawers = TableDeclaration(
        name: "drawers",
        columns: [.text("id"), .text("content"), .text("subject", nullable: true)],
        primaryKey: ["id"]
    )

    static let schema = SchemaDeclaration(
        kitID: "UndeclaredProjectionKeyID",
        version: 1,
        tables: [drawers]
    )
}
