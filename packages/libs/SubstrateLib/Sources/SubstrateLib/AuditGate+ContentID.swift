// AuditGate+ContentID.swift
//
// `AuditGate.contentID`, the deterministic audit event identity.

import Foundation
import SubstrateTypes
import SubstrateKernel

extension AuditGate {
    /// Deterministic event identity: SHA-256 over a stable wire encoding
    /// of the identifying fields, folded into a UUID. By name, not by
    /// ordinal, so identity is vocabulary-set-independent.
    static func contentID(
        estateUuid: UUID, rowId: UUID, hlc: HLC, verb: String,
        after: (Int64, Int64, Int64), afterAnchor: LatticeAnchor
    ) -> UUID {
        var bytes: [UInt8] = []
        func put(_ u: UUID) { withUnsafeBytes(of: u.uuid) { bytes.append(contentsOf: $0) } }
        func put64(_ v: UInt64) { for s in stride(from: 56, through: 0, by: -8) { bytes.append(UInt8((v >> s) & 0xFF)) } }
        put(estateUuid); put(rowId)
        bytes.append(contentsOf: hlc.wireBytes)
        bytes.append(contentsOf: Array(verb.utf8)); bytes.append(0)
        put64(UInt64(bitPattern: after.0)); put64(UInt64(bitPattern: after.1)); put64(UInt64(bitPattern: after.2))
        put64(afterAnchor.udcCode); put64(afterAnchor.qidPointer)
        let h = SHA256.hash(bytes)
        // Fold the 32-byte digest into a 16-byte UUID (first 16 bytes;
        // collision-resistant for identity purposes).
        let u = (h[0],h[1],h[2],h[3],h[4],h[5],h[6],h[7],h[8],h[9],h[10],h[11],h[12],h[13],h[14],h[15])
        return UUID(uuid: u)
    }
}
