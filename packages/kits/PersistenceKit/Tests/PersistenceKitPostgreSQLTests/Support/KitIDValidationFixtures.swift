// KitIDValidationFixtures.swift
//
// The kit IDs, declarations and registration routes of PostgreSQLKitIDValidationTests
// (KitIDValidationTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLKitIDValidationTests {
    /// Refused IDs shared byte for byte with Rust. Embedded, leading and trailing
    /// spaces are distinct refusal cases; neither end of an ID is trimmed.
    static let invalidKitIDs = [
        "", "cafe\u{0301}", "caf\u{00e9}", "has space", "\u{0000}", "\u{001f}", "\u{007f}", "\u{03bb}", "\u{1f680}",
        " PlainKit", "PlainKit ",
    ]

    /// Kit IDs the rule accepts: an ordinary ID, both inclusive boundaries, the
    /// punctuation set, and every printable byte in one ID.
    static let validKitIDs = [
        "PlainKit", "!", "~", "!kit:.-_/~'\"[]",
        String(decoding: Array(UInt8(0x21)...UInt8(0x7E)), as: UTF8.self),
    ]

    /// The kits the populated estate holds.
    static let populatedKits = ["OldKit", "Bystander", "NewKit"]

    /// The kits a rename case reads: the populated ones plus two that never exist.
    /// All are valid IDs; the invalid IDs are covered by the whole-ledger snapshot.
    static let renameKits = ["OldKit", "Bystander", "NewKit", "FreshNew", "NoSuchKit"]

    /// The tables the registration cases read.
    static let refusedTables = ["drawers", "kit_id_refused_probe"]

    /// `drawers` in the base layout.
    static let drawersBase = TableDeclaration(
        name: "drawers", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    /// The table the refused registrations would create: declared wide, with a note column.
    static let refusedWide = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    /// The same table declared narrow. A registration that left the wide layout behind would differ from this.
    static let refusedNarrow = TableDeclaration(
        name: "kit_id_refused_probe", columns: [.uuid("id")], primaryKey: ["id"])

    /// The probe that closes each registration case: a valid kit declaring the narrow layout.
    static func probeLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: "ProbeKit", version: 1, tables: [refusedNarrow])
    }

    /// `kitID` at version 1 with the base `drawers` layout.
    static func baseLayout(_ kitID: String) -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: [drawersBase])
    }

    /// A one-table declaration whose table name is unique to `index`.
    static func validTable(_ index: Int) -> TableDeclaration {
        TableDeclaration(name: "kit_id_probe_\(index)", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])
    }

    /// The registration routes into PostgreSQL. Each takes a declaration and must refuse an invalid kit ID.
    enum Route: CaseIterable {
        case opening, openingExisting, migrating

        /// Runs the route with `schema`.
        func run(_ storage: any Storage, _ schema: SchemaDeclaration) async throws {
            switch self {
            case .opening: try await storage.open(schema: schema)
            case .openingExisting: try await storage.openExisting(schema: schema)
            case .migrating: try await storage.migrate(to: schema)
            }
        }
    }

    /// The declaration each route would accept for `kitID` if the ID were valid. openExisting takes version 0
    /// with no tables, the ledger reading of an unknown ID, so nothing can be missing or mismatched. The other
    /// routes declare `kit_id_refused_probe` at version 1.
    static func acceptable(_ route: Route, kitID: String) -> SchemaDeclaration {
        switch route {
        case .openingExisting:
            return SchemaDeclaration(kitID: kitID, version: 0, tables: [])
        case .opening, .migrating:
            return SchemaDeclaration(kitID: kitID, version: 1, tables: [refusedWide])
        }
    }
}
