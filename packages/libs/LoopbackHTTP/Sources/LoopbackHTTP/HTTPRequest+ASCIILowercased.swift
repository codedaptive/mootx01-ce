// HTTPRequest+ASCIILowercased.swift
//
// The ASCII case fold shared by header-name parsing and the Bearer scheme match.

extension HTTPRequest {
    /// Folds ASCII A-Z to a-z; every other scalar is returned unchanged.
    static func asciiLowercased(_ scalar: Unicode.Scalar) -> Unicode.Scalar {
        ("A"..."Z").contains(scalar) ? Unicode.Scalar(UInt8(scalar.value) | 0x20) : scalar
    }
}
