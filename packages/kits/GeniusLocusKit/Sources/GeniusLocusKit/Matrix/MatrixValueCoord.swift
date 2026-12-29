// MatrixValueCoord.swift
//
// One O/T coordinate of the matrix tier. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

/// A (field, value) coordinate for the O and T matrices. Values
/// outside the four-block fingerprint — strings, integers, bytes —
/// are first-class here so the tier can hold "field X equals string
/// Y" co-occurrence without quantising into a bitmap.
public struct MatrixValueCoord: Hashable, Sendable, Codable {
    public let fieldPath: String
    public let value: UnifiedAuditValue

    public init(fieldPath: String, value: UnifiedAuditValue) {
        self.fieldPath = fieldPath
        self.value = value
    }
}
