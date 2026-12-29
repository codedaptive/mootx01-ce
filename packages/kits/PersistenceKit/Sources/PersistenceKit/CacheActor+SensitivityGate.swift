// CacheActor+SensitivityGate.swift
//
// The sensitivity gate on hot-tier admission.

import Foundation
import SubstrateTypes

extension CacheActor {
    // MARK: — Sensitivity gate

    /// Returns `true` when `row` is eligible for the hot tier.
    ///
    /// Sensitivity is encoded in the `provenance` bitmap at bits 30–35 (6-bit
    /// field, scale-gapped per cookbook §2.5 v0.6). The gate converts the raw
    /// field value to an ordinal (0–3) and compares it against the config
    /// threshold, which is also expressed as an ordinal.
    ///
    ///   - Column absent              → admit (no sensitivity constraint)
    ///   - ordinal > threshold        → reject
    ///   - ordinal == 3 (Secret)      → reject always regardless of threshold
    ///   - Unrecognised bit pattern   → reject (fail closed)
    ///   - Unparseable value type     → reject (fail closed)
    func isAdmissible(_ row: StorageRow) -> Bool {
        guard let provenanceValue = row["provenance"] else { return true }
        let raw: Int64
        switch provenanceValue {
        case .int(let i):    raw = i
        case .bitmap(let i): raw = i
        default:             return false   // fail closed on unrecognised type
        }
        // Sensitivity at capture lives in bits 30–35 of the provenance bitmap
        // (6-bit field, scale-gapped: 0/16/32/48 per cookbook §2.5 v0.6).
        let rawField = Int((raw >> 30) & 0x3F)
        let ordinal: Int
        switch rawField {
        case 0:  ordinal = 0  // Normal
        case 16: ordinal = 1  // Elevated
        case 32: ordinal = 2  // Restricted
        case 48: ordinal = 3  // Secret
        default: return false // Unrecognised bit pattern → fail closed
        }
        // Hard Secret exclusion is defence-in-depth: threshold is already
        // clamped to ≤2 by EstateCacheConfig, but this guard remains correct
        // even if the clamp were ever bypassed.
        if ordinal == 3 { return false }
        return ordinal <= config.sensitivityThreshold
    }
}
