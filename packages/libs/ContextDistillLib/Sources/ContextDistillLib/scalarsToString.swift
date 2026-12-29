// Intent-atom layer (distill_plus_converter.py): String construction from Unicode scalars.

import Foundation

/// Converts an array of Unicode scalars to a `String`.
func scalarsToString(_ scalars: [Unicode.Scalar]) -> String {
    var s = ""
    s.unicodeScalars.append(contentsOf: scalars)
    return s
}

/// Converts a range of `[Unicode.Scalar]` to a `String`.
func scalarsToString(_ scalars: [Unicode.Scalar], _ range: Range<Int>) -> String {
    var s = ""
    s.unicodeScalars.append(contentsOf: scalars[range])
    return s
}
