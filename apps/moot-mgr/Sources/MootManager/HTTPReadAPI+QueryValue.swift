// HTTPReadAPI+QueryValue.swift
//
// Single query-string value extraction.

import Foundation
import MootProductIdentity
import OSLog
import LoopbackHTTP

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

extension HTTPReadAPI {
    /// Extract a single query-string value by key from a raw `a=b&c=d` query.
    ///
    /// Returns the percent-decoded value for `key`, or nil if absent. Only the
    /// first occurrence is honoured. Used by `GET /api/graph` for the optional
    /// `?estate=` filter; kept tiny and dependency-free (the wire parser does not
    /// decompose the query itself).
    static func queryValue(_ key: String, in query: String) -> String? {
        for pair in query.split(separator: "&") {
            let kv = pair.split(separator: "=", maxSplits: 1, omittingEmptySubsequences: false)
            guard kv.first.map(String.init) == key else { continue }
            let raw = kv.count > 1 ? String(kv[1]) : ""
            return raw.removingPercentEncoding ?? raw
        }
        return nil
    }
}
