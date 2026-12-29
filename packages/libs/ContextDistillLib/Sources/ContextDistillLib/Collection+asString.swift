// String construction from a collection of Unicode scalars.

import Foundation

// MARK: - Internal helpers

/// Converts any `Collection<Unicode.Scalar>` to a Swift `String`.
extension Collection where Element == Unicode.Scalar {
    /// Builds a `String` from the scalar collection.
    func asString() -> String {
        var s = ""
        s.unicodeScalars.append(contentsOf: self)
        return s
    }
}
