// renumberPlaceholders.swift
//
// Shift compiled `$N` placeholders so they follow binds already in the statement.

import Foundation

/// Rewrite each `$k` with k in `1...count` as `$(k + startIndex - 1)`, in one
/// left-to-right UTF-8 scan. A placeholder is `$` plus its whole run of ASCII
/// digits, so `$1` never matches inside `$10`, and written output is never
/// scanned again. Any other `$<digits>` (k == 0 or k > count) is copied as is.
///
/// Text inside single-quoted SQL literals is copied unchanged: the predicate
/// compiler emits placeholders only outside quotes, while `.literal` values may
/// contain `$1`. A doubled `''` escape toggles twice, so a plain toggle suffices.
///
/// Returns `sql` unchanged when `count == 0` or `startIndex == 1`.
func renumberPlaceholders(_ sql: String, count: Int, startIndex: Int) -> String {
    guard count > 0, startIndex != 1 else { return sql }
    let dollar = UInt8(ascii: "$"), quote = UInt8(ascii: "'")
    let zero = UInt8(ascii: "0"), nine = UInt8(ascii: "9")
    let bytes = Array(sql.utf8)
    var out: [UInt8] = []
    out.reserveCapacity(bytes.count + 8)
    var inQuote = false
    var i = 0
    while i < bytes.count {
        let b = bytes[i]
        i += 1
        if b == quote { inQuote.toggle() }
        guard b == dollar, !inQuote else { out.append(b); continue }
        var end = i
        while end < bytes.count, (zero...nine).contains(bytes[end]) { end += 1 }
        let digits = bytes[i..<end]
        // An over-long run cannot parse as Int; it is out of range, so it is copied.
        if let k = Int(String(decoding: digits, as: UTF8.self)), (1...count).contains(k) {
            out.append(contentsOf: "$\(k + startIndex - 1)".utf8)
        } else {
            out.append(b)
            out.append(contentsOf: digits)
        }
        i = end
    }
    return String(decoding: out, as: UTF8.self)
}
