// InList.swift
//
// Bounded `IN (...)` lists: one statement per chunk of at most
// `InList.chunkSize` values.
//
// SQLite refuses a statement with more bound variables than its
// SQLITE_MAX_VARIABLE_NUMBER (32,766 in current builds, 999 in older ones),
// failing the whole call with "too many SQL variables". A
// `StoragePredicate.in` built from a caller-supplied or data-sized list
// therefore has to be split across statements. `InList` does the split;
// the RowStore extension in RowStore+InList.swift runs one statement per
// chunk and merges the results, so a call site states the whole list and
// gets the same answer one unbounded statement would give.
//

import Foundation

/// The bound on one `IN (...)` list and the splitter that enforces it.
public enum InList {
    /// Most values bound into one `IN (...)` list.
    ///
    /// 900 stays under the oldest SQLite variable ceiling (999) and leaves
    /// headroom for the other bound values a wrapping predicate adds (an
    /// equality on a model id, a tombstone test, the audit values of an
    /// update). Every chunked read in the kits uses this one bound so the
    /// two ports and every call site agree.
    public static let chunkSize = 900

    /// Split `values` into runs of at most `chunkSize`, in order. An empty
    /// list yields no chunks (no statement is needed for it).
    public static func chunks<T>(_ values: [T]) -> [ArraySlice<T>] {
        var result: [ArraySlice<T>] = []
        var start = 0
        while start < values.count {
            let end = min(start + chunkSize, values.count)
            result.append(values[start..<end])
            start = end
        }
        return result
    }

    /// The predicate for one chunk: `column IN chunk`, AND-ed with `extra`
    /// when the caller supplies one.
    public static func predicate(
        column: Column, chunk: ArraySlice<TypedValue>, extra: StoragePredicate?
    ) -> StoragePredicate {
        let inList = StoragePredicate.in(column, Array(chunk))
        guard let extra else { return inList }
        return .and([extra, inList])
    }
}
