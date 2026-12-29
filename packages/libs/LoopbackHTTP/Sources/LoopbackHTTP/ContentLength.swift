// ContentLength.swift
//
// RFC 9110 §8.6: Content-Length = 1*DIGIT. A value is accepted only when, after SP and
// HTAB are trimmed from both ends, it is one or more ASCII digits whose decimal value
// fits in Int; a sign, an inner space, any other character or an overflow is invalid,
// never coerced. `Int(_:)` would accept "-1" and "+5", and a negative length would trap
// `Data.prefix` when the body is cut to it.

/// A Content-Length header value, parsed.
public enum ContentLength: Sendable, Equatable {
    /// The header is not present.
    case absent
    /// The declared body length, in bytes.
    case length(Int)
    /// The header is present but is not 1*DIGIT within Int.
    case invalid

    /// Parse a Content-Length value; nil means the header is absent. SP and HTAB
    /// (`HTTPRequest.headerOWS`) are trimmed from both ends first.
    public static func parse(_ value: String?) -> ContentLength {
        guard let value else { return .absent }
        var scalars = value.unicodeScalars.drop { HTTPRequest.headerOWS.contains($0) }
        while let end = scalars.last, HTTPRequest.headerOWS.contains(end) { scalars.removeLast() }
        guard !scalars.isEmpty else { return .invalid }
        var length = 0
        for scalar in scalars {
            guard ("0"..."9").contains(scalar) else { return .invalid }
            let (shifted, shiftOverflow) = length.multipliedReportingOverflow(by: 10)
            let (sum, sumOverflow) = shifted.addingReportingOverflow(Int(scalar.value - 48))
            guard !shiftOverflow, !sumOverflow else { return .invalid }
            length = sum
        }
        return .length(length)
    }
}
