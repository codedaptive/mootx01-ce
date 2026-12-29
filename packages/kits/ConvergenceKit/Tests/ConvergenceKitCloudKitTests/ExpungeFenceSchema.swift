// ExpungeFenceSchema.swift: the fixture schema, side-table names, predicate bindings and rollback error of the expunge fence tests.

import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit

/// All predicate bindings, including table_name, not just the IN-list values.
func fencePredicateBindings(_ predicate: StoragePredicate?) -> [TypedValue] {
    guard let predicate else { return [] }
    switch predicate {
    case .and(let children), .or(let children): return children.flatMap { fencePredicateBindings($0) }
    case .not(let child): return fencePredicateBindings(child)
    case .literal: return []
    case .eq(_, let value), .neq(_, let value), .lt(_, let value), .lte(_, let value),
         .gt(_, let value), .gte(_, let value): return [value]
    case .in(_, let values): return values
    case .like(_, let pattern, let escape): return [.text(pattern)] + (escape.map { [.text(String($0))] } ?? [])
    case .bitmaskAll(_, let mask), .bitmaskAny(_, let mask), .bitmaskNone(_, let mask): return [.int(mask)]
    case .bitwiseEq(_, let expected, let mask): return [.int(mask), .int(expected)]
    case .isTrue, .isFalse, .isNull, .isNotNull, .isText: return []
    }
}

// MARK: - Fixtures

let fenceTable = CKSideSchema.outboundFenceTable
let outboxTable = CKSideSchema.outboxTable

/// Two application tables, both with an id and a title, for the Storage schema under test.
let fixtureSchema = SchemaDeclaration(
    kitID: "TestKit",
    version: 1,
    tables: ["items", "other"].map { name in
        TableDeclaration(
            name: name,
            columns: [.uuid("id"), .text("title")],
            primaryKey: ["id"]
        )
    }
)

/// The error a transaction block throws to force a rollback.
struct ExpungeFenceRollback: Error {}
