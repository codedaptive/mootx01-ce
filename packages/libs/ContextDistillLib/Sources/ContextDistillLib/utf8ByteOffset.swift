// Python-semantics text helper over Unicode scalars (code-point index unit): code-point index to UTF-8 byte offset.

import Foundation

// MARK: - UTF-8 byte offset

/// Returns the UTF-8 byte offset corresponding to code-point index `cpIndex`
/// in `scalars`.
///
/// Python uses code points as its index unit (str[i] is the i-th Unicode
/// scalar).  Swift struct fields in the oracle output carry both `start` (code
/// points) and `start_utf8_byte` (bytes).  This function converts between them.
///
/// - Parameters:
///   - cpIndex: A code-point index (0-based) into `scalars`.
///   - scalars: The full scalar array.
/// - Returns: The byte offset into the equivalent UTF-8 encoding.
///   Returns `scalars.utf8ByteCount` when `cpIndex == scalars.count`.
/// - Precondition: `cpIndex` is in `0 ... scalars.count`.
public func utf8ByteOffset(forCodePoint cpIndex: Int, in scalars: [Unicode.Scalar]) -> Int {
    precondition(cpIndex >= 0 && cpIndex <= scalars.count,
                 "cpIndex \(cpIndex) out of range [0, \(scalars.count)]")
    var bytes = 0
    for i in 0 ..< cpIndex {
        bytes += scalars[i].utf8.count
    }
    return bytes
}
