// TypedValueComparator.swift

import Foundation
import PersistenceKit

/// Three-way comparison of two `TypedValue`s, byte-exact for text, blob and json.
enum TypedValueComparator {
    /// -1, 0 or 1 as `a` orders before, equal to or after `b`; nil when the two
    /// are non-NULL values of incompatible types. NULL orders before every
    /// value and equals NULL; the upsert conflict lookup and the element-wise
    /// array arm below reach those cases, and ORDER BY sorts with
    /// `datasetSortCompare`, not here. `PredicateEvaluator` handles scalar
    /// int/float pairs and UNKNOWN from NULL or scalar NaN before delegating
    /// other pairs here; array elements retain this stored-value comparison.
    static func compare(_ a: TypedValue, _ b: TypedValue) -> Int? {
        switch (a, b) {
        case (.null, .null): return 0
        case (.null, _): return -1
        case (_, .null): return 1
        case (.bool(let x), .bool(let y)):
            return (x ? 1 : 0) - (y ? 1 : 0)
        case (.int(let x), .int(let y)):
            return x == y ? 0 : (x < y ? -1 : 1)
        case (.bitmap(let x), .bitmap(let y)):
            return x == y ? 0 : (x < y ? -1 : 1)
        case (.float(let x), .float(let y)):
            return x == y ? 0 : (x < y ? -1 : 1)
        case (.text(let x), .text(let y)):
            // UTF-8 byte order — matching SQLite BINARY collation
            // (byte-lexicographic). Do NOT use Swift String `<` or `==`:
            // Swift compares after Unicode canonical normalization, so two byte-inequal
            // strings (e.g. precomposed "é" vs decomposed "e\u{0301}") may compare
            // equal or in different order than their bytes. The byte-equality check
            // preserves strict three-way semantics: 0 only when bytes are identical,
            // not merely when strings are canonically equivalent.
            // Collation locked to byte order for cross-backend/cross-leg parity
            if x.utf8.elementsEqual(y.utf8) { return 0 }
            return x.utf8.lexicographicallyPrecedes(y.utf8) ? -1 : 1
        case (.timestamp(let x), .timestamp(let y)):
            return x == y ? 0 : (x < y ? -1 : 1)
        case (.uuid(let x), .uuid(let y)):
            return x.uuidString == y.uuidString ? 0 : (x.uuidString < y.uuidString ? -1 : 1)
        case (.uuid(let x), .text(let y)):
            // Both SQLite ports store a .uuid as its uppercase hyphenated text, so
            // there a .uuid and that text are the same stored value: a .uuid
            // operand finds a row whose key was written as the text, and the
            // reverse, and an upsert of one over the other conflicts and merges.
            // Compared here as that text, by bytes.
            // Uuid values compare as their text, the same as Text values.
            return compare(.text(x.uuidString), .text(y))
        case (.text(let x), .uuid(let y)):
            return compare(.text(x), .text(y.uuidString))
        case (.hlc(let x), .hlc(let y)):
            // HLC order is (physicalTime, logicalCount, nodeID) — compare via
            // the HLC Comparable. The packed integer does NOT preserve this
            // order (its layout puts node and logical above physical —
            // HLC_PACKED_ORDER_UNSOUND), so packed comparison is wrong here.
            return x == y ? 0 : (x < y ? -1 : 1)
        case (.blob(let x), .blob(let y)):
            // Byte-wise lexicographic compare, matching SQLite
            // BLOB affinity ordering. Used by .eq/.neq/.in (equality contract) and
            // .lt/.lte/.gt/.gte (ordering predicates) on blob columns.
            if x == y { return 0 }
            return x.lexicographicallyPrecedes(y) ? -1 : 1
        case (.json(let x), .json(let y)):
            // json is pre-encoded bytes; compare byte-wise, same as blob.
            // The kit invariant is that json values are stored as the caller-supplied
            // bytes — equality means identical bytes, NOT JSON semantic equivalence.
            // Same reason as above.
            if x == y { return 0 }
            return x.lexicographicallyPrecedes(y) ? -1 : 1
        case (.fingerprint(let x), .fingerprint(let y)):
            // Block-wise compare in declaration order (block0 … block3 = bits 0–255),
            // each block as an unsigned integer: the first differing block decides.
            // This is not the byte-array order of the little-endian wire form, whose
            // first byte is the low byte of block0.
            let xWords = [x.block0, x.block1, x.block2, x.block3]
            let yWords = [y.block0, y.block1, y.block2, y.block3]
            for (bx, by) in zip(xWords, yWords) {
                if bx != by { return bx < by ? -1 : 1 }
            }
            return 0
        case (.array(let xs), .array(let ys)):
            // Element-wise recursive compare; length is the tiebreak (shorter < longer
            // when all shared elements are equal). Returns nil if any element pair is
            // incomparable (mismatched TypedValue cases), propagating nil upward
            // consistent with the mismatched-type contract of the overall comparator.
            for (xe, ye) in zip(xs, ys) {
                guard let cmp = TypedValueComparator.compare(xe, ye) else { return nil }
                if cmp != 0 { return cmp }
            }
            return xs.count == ys.count ? 0 : (xs.count < ys.count ? -1 : 1)
        default:
            return nil
        }
    }
}
