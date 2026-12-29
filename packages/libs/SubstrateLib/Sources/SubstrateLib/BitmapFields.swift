// BitmapFields.swift
//
// The three bitmap fields I-22 governs.

/// The three bitmap fields whose interactions I-22 governs.
/// Per cookbook § 2.8 (the bitmap-field verification table)
/// and § 9.5 forbidden combinations.
public struct BitmapFields: Sendable {
    public let adjective: UInt64
    public let operational: UInt64
    public let provenance: UInt64

    public init(adjective: UInt64, operational: UInt64,
                provenance: UInt64) {
        self.adjective = adjective
        self.operational = operational
        self.provenance = provenance
    }
}
