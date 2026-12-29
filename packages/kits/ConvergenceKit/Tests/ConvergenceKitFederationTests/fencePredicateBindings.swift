// fencePredicateBindings.swift: the bound parameters a StoragePredicate contributes, counted by the fence chunking tests.

import PersistenceKit
import SubstrateTypes

/// Bound parameters contributed by a predicate; table_name's equality counts too.
func fencePredicateBindings(_ predicate: StoragePredicate?) -> [TypedValue] {
    guard let predicate else { return [] }
    switch predicate {
    case .and(let children), .or(let children): return children.flatMap { fencePredicateBindings($0) }
    case .not(let child): return fencePredicateBindings(child)
    case .literal: return []
    case .eq(_, let value), .neq(_, let value), .lt(_, let value), .lte(_, let value),
         .gt(_, let value), .gte(_, let value): return [value]
    case .in(_, let values): return values
    case .like(_, let pattern, let escape):
        return [.text(pattern)] + (escape.map { [.text(String($0))] } ?? [])
    case .bitmaskAll(_, let mask), .bitmaskAny(_, let mask), .bitmaskNone(_, let mask): return [.int(mask)]
    case .bitwiseEq(_, let expected, let mask): return [.int(mask), .int(expected)]
    case .isTrue, .isFalse, .isNull, .isNotNull, .isText: return []
    }
}
