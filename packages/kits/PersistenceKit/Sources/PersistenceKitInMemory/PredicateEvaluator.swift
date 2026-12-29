// PredicateEvaluator.swift

import Foundation
import PersistenceKit

/// Evaluates a `StoragePredicate` against one InMemory row with SQLite
/// three-valued logic: every node yields TRUE, FALSE or UNKNOWN, the value a
/// comparison with NULL takes. A row matches only when the whole predicate is
/// TRUE; UNKNOWN at the top is no match, as in a SQL `WHERE` clause.
enum PredicateEvaluator {
    /// Whether `row` satisfies `predicate`: its result under SQLite
    /// three-valued logic (`evaluateThreeValued`) is TRUE. UNKNOWN, like
    /// FALSE, is no match.
    static func evaluate(_ predicate: StoragePredicate, against row: [String: TypedValue]) -> Bool {
        evaluateThreeValued(predicate, against: row) == true
    }

    static func evaluateThreeValued(_ predicate: StoragePredicate, against row: [String: TypedValue]) -> Bool? {
        switch predicate {
        case .and(let preds):
            var sawUnknown = false
            for p in preds {
                switch evaluateThreeValued(p, against: row) {
                case false?: return false
                case nil: sawUnknown = true
                case true?: break
                }
            }
            return sawUnknown ? nil : true
        case .or(let preds):
            var sawUnknown = false
            for p in preds {
                switch evaluateThreeValued(p, against: row) {
                case true?: return true
                case nil: sawUnknown = true
                case false?: break
                }
            }
            return sawUnknown ? nil : false
        case .not(let p):
            return evaluateThreeValued(p, against: row).map { !$0 }
        case .isTrue: return true
        case .isFalse: return false
        // The literal wrapper changes only how SQL backends render the values.
        case .literal(let p): return evaluateThreeValued(p, against: row)
        case .eq(let col, let v):
            // UTF-8 byte equality via TypedValueComparator, matching SQLite BINARY collation.
            // Do NOT use TypedValue == : Swift String == applies Unicode canonical
            // normalisation, so a precomposed and a decomposed form of the same letter
            // compare equal even though their bytes differ. After NULL and scalar
            // NaN handling, incompatible types yield inner nil: not-equal.
            // Equality and orderings share nonNullOrder: scalar numeric policy
            // first, then the stored-value comparator for other pairs.
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? 1) == 0
        case .neq(let col, let v):
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? 1) != 0
        case .lt(let col, let v):
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? 1) < 0
        case .lte(let col, let v):
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? 1) <= 0
        case .gt(let col, let v):
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? -1) > 0
        case .gte(let col, let v):
            guard let order = nonNullOrder(row[col.name], v) else { return nil }
            return (order ?? -1) >= 0
        case .isNull(let col):
            return (row[col.name] ?? .null).isNull
        case .isNotNull(let col):
            return !(row[col.name] ?? .null).isNull
        case .isText(let col):
            return row[col.name]?.isStoredAsText ?? false
        case .in(let col, let values):
            // SQLite: `x IN ()` is FALSE for every x, NULL and NaN included.
            if values.isEmpty { return false }
            let v = row[col.name] ?? .null
            // Use the scalar comparison rules per member, including byte-exact
            // text equality. A match takes precedence over UNKNOWN comparisons
            // from NULL or scalar NaN on either side.
            var sawUnknownMember = false
            for member in values {
                guard let order = nonNullOrder(v, member) else {
                    sawUnknownMember = true
                    continue
                }
                if order == 0 { return true }
            }
            return sawUnknownMember ? nil : false
        case .like(let col, let pattern, let escape):
            let v = row[col.name] ?? .null
            if v.isNull { return nil }
            guard case .text(let s) = v else { return false }
            return LikeMatcher.matches(s, pattern: pattern, escape: escape)
        case .bitmaskAll(let col, let mask):
            return sqliteIntegerCast(row[col.name] ?? .null).map { ($0 & mask) == mask }
        case .bitmaskAny(let col, let mask):
            return sqliteIntegerCast(row[col.name] ?? .null).map { ($0 & mask) != 0 }
        case .bitmaskNone(let col, let mask):
            return sqliteIntegerCast(row[col.name] ?? .null).map { ($0 & mask) == 0 }
        case .bitwiseEq(let col, let expected, let mask):
            return sqliteIntegerCast(row[col.name] ?? .null).map { ($0 & mask) == expected }
        }
    }
}
