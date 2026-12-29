// UnifiedAuditEntry+ContentID.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

extension UnifiedAuditEntry {
    /// Build the canonical wire-encoding bytes that feed the content
    /// hash. Encoding is little-endian and length-prefixed; round-trip
    /// stability matters because two replicas must produce identical
    /// bytes for the same logical entry.
    static func wireBytes(
        tier: AuditTier,
        hlc: HLC,
        verb: UnifiedAuditVerb,
        rowID: UUID,
        fieldPath: String,
        beforeValue: UnifiedAuditValue,
        afterValue: UnifiedAuditValue,
        originRowID: UUID?
    ) -> [UInt8] {
        var out: [UInt8] = []
        out.append(contentsOf: Array(tier.rawValue.utf8))
        out.append(0x1F)
        out.append(contentsOf: hlc.wireBytes)
        out.append(contentsOf: Array(verb.rawValue.utf8))
        out.append(0x1F)
        withUnsafeBytes(of: rowID.uuid) { buf in
            out.append(contentsOf: buf)
        }
        let pathBytes = Array(fieldPath.utf8)
        let pathLen = UInt32(pathBytes.count)
        for shift in stride(from: 0, through: 24, by: 8) {
            out.append(UInt8((pathLen >> shift) & 0xFF))
        }
        out.append(contentsOf: pathBytes)
        out.append(contentsOf: beforeValue.wireBytes)
        out.append(contentsOf: afterValue.wireBytes)
        if let origin = originRowID {
            out.append(0x01)
            withUnsafeBytes(of: origin.uuid) { buf in
                out.append(contentsOf: buf)
            }
        } else {
            out.append(0x00)
        }
        return out
    }

    static func computeID(
        tier: AuditTier,
        hlc: HLC,
        verb: UnifiedAuditVerb,
        rowID: UUID,
        fieldPath: String,
        beforeValue: UnifiedAuditValue,
        afterValue: UnifiedAuditValue,
        originRowID: UUID?
    ) -> [UInt8] {
        let bytes = wireBytes(
            tier: tier, hlc: hlc, verb: verb, rowID: rowID,
            fieldPath: fieldPath, beforeValue: beforeValue,
            afterValue: afterValue, originRowID: originRowID
        )
        return UnifiedAuditSHA256.hash(bytes)
    }

    /// Returns true if this entry's `id` matches the SHA-256 of its
    /// wire encoding — i.e., the entry is self-consistent. A legitimate
    /// locally-produced entry always passes; an externally-supplied entry
    /// whose id was crafted to collide with a different entry fails.
    ///
    /// Used by `UnifiedAuditLog` on every ingress path (add, merge,
    /// decode) as the structural defence against same-id/different-content
    /// CRDT forgery (codex a477800).
    func contentIDMatches() -> Bool {
        let expected = Self.computeID(
            tier: tier, hlc: hlc, verb: verb, rowID: rowID,
            fieldPath: fieldPath, beforeValue: beforeValue,
            afterValue: afterValue, originRowID: originRowID
        )
        return expected == id
    }
}
