// MatrixTier+decodeValueRepr.swift
//
// The inverse of the T coordinate encoding. The matrix tier and its
// coordinate model are described in MatrixTier.swift.

import Foundation
import SubstrateTypes
// SubstrateML is imported here to access TemporalCausalityFold,
// the canonical T-matrix engine (cookbook §6.4). Importing SubstrateML
// (algorithms) does not invert the kit layering graph.
import SubstrateML

extension MatrixTier {
    /// Decode a `TemporalFieldCoord.valueRepr` string back to a
    /// `UnifiedAuditValue`. Used at the GeniusLocusKit boundary when
    /// converting fold output to MatrixValueCoord.
    ///
    /// This is the inverse of the encoding applied in `rebuildTemporal`:
    ///   "bitmap:\(v)"    → .bitmap(v)
    ///   "string:\(s)"    → .string(s)
    ///   "integer:\(v)"   → .integer(v)
    ///   "bytes:\(count)" → .bytes([]) (count used for matching; content
    ///                       is not round-tripped — T is keyed by repr only)
    ///   "null"           → .null
    ///   anything else    → .string(repr) (safe fallback)
    static func decodeValueRepr(_ repr: String) -> UnifiedAuditValue {
        if repr == "null" { return .null }
        if repr.hasPrefix("bitmap:"),
           let v = UInt64(repr.dropFirst("bitmap:".count)) {
            return .bitmap(v)
        }
        if repr.hasPrefix("integer:"),
           let v = Int64(repr.dropFirst("integer:".count)) {
            return .integer(v)
        }
        if repr.hasPrefix("bytes:") {
            // Bytes content is not round-tripped; only the field identity
            // matters for T-matrix keying.
            return .bytes([])
        }
        if repr.hasPrefix("string:") {
            return .string(String(repr.dropFirst("string:".count)))
        }
        return .string(repr)
    }
}
