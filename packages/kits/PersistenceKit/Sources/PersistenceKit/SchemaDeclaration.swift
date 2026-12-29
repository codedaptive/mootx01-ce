// SchemaDeclaration.swift
//
// Schema declaration for the PersistenceKit storage surface.
// Typed Swift structs. No result builder. Kits declare their
// schema once; PersistenceKit emits backend-native DDL.

import Foundation

public struct SchemaDeclaration: Sendable {
    /// Non-empty printable ASCII, bytes 0x21 through 0x7E inclusive; checked at registration.
    public let kitID: String
    public let version: Int
    public let tables: [TableDeclaration]
    public let indices: [IndexDeclaration]
    public let migrations: [Migration]

    public init(
        kitID: String,
        version: Int,
        tables: [TableDeclaration],
        indices: [IndexDeclaration] = [],
        migrations: [Migration] = []
    ) {
        self.kitID = kitID
        self.version = version
        self.tables = tables
        self.indices = indices
        self.migrations = migrations
    }
}
