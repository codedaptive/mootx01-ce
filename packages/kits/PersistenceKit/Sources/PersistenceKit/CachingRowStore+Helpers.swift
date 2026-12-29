// CachingRowStore+Helpers.swift
//
// Predicate helpers of the caching decorator.

import Foundation
import SubstrateTypes

extension CachingRowStore {
    // MARK: — Helpers

    /// Extract a `RowKey` UUID from `.eq(_, .uuid(key))` predicates.
    /// Returns `nil` for any other predicate shape.
    ///
    /// A UUID-shaped `.text` key, and the two-spelling `.in` id lookup
    /// LocusKit builds, are deliberately not fast-pathed: two spellings of one
    /// UUID (uppercase and lowercase text, distinct stored rows to the
    /// backend) derive one `RowKey`, so a cache keyed that way could answer a
    /// lookup with the other spelling's row.
    func extractKey(from predicate: StoragePredicate?) -> RowKey? {
        guard let predicate else { return nil }
        if case .eq(_, let value) = predicate, case .uuid(let uuid) = value {
            return uuid
        }
        return nil
    }
}
