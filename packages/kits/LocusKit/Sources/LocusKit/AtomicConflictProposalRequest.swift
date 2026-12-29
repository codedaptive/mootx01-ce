// AtomicConflictProposalRequest.swift
//
// Input for one contradiction proposal filed under one serializable store
// transaction, and its digests.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

/// Input for one contradiction proposal that must be checked and filed under
/// the same serializable store transaction.  Higher layers retain only these
/// digests; they never provide a cached drawer body to the write path.
public struct AtomicConflictProposalRequest: Sendable {
    public let sourceDrawerID: String
    public let targetDrawerID: String
    public let pairKey: String
    public let tier: UInt8
    public let renewalIdentity: String
    public let label: String
    public let replayIdentity: String
    public let sourceDigest: String
    public let evidenceDigest: String
    public let declineSuppresses: @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool

    /// Retain a selected proposal's identities and digests, plus the caller's
    /// decline policy. The filer supplies its fixed actor and the call's `now`.
    public init(
        sourceDrawerID: String, targetDrawerID: String, pairKey: String,
        tier: UInt8, renewalIdentity: String, label: String, replayIdentity: String,
        sourceDigest: String, evidenceDigest: String,
        declineSuppresses: @escaping @Sendable (UInt8, String, [(tier: UInt8?, label: String)]) -> Bool
    ) {
        self.sourceDrawerID = sourceDrawerID
        self.targetDrawerID = targetDrawerID
        self.pairKey = pairKey
        self.tier = tier
        self.renewalIdentity = renewalIdentity
        self.label = label
        self.replayIdentity = replayIdentity
        self.sourceDigest = sourceDigest
        self.evidenceDigest = evidenceDigest
        self.declineSuppresses = declineSuppresses
    }

    /// Bind the stored-case drawer material and the selected finding with the
    /// shared length-prefixed SHA-256 format (LOCUSKIT_SPEC § 5). Unsupported
    /// drawer timestamps throw `invalidContent`, never digest a clamped instant.
    public static func digests(
        source: Drawer, target: Drawer, tier: UInt8, renewalIdentity: String
    ) throws -> (sourceDigest: String, evidenceDigest: String) {
        let sourceDigest = hexDigest(try drawerMaterial(source))
        let targetDigest = hexDigest(try drawerMaterial(target))
        var evidence = Data()
        append(sourceDigest, to: &evidence)
        append(targetDigest, to: &evidence)
        evidence.append(tier)
        append(renewalIdentity, to: &evidence)
        return (sourceDigest, hexDigest(evidence))
    }

    static func epochMilliseconds(_ date: Date) throws -> Int64 {
        // Validate the codec's rounded millisecond before it can clamp, so
        // unsupported evidence cannot bind to a different, readable instant.
        // Match the codec's 2001-to-Unix epoch offset and half-millisecond
        // rounding bias instead of truncating Date's floating-point seconds.
        let raw = (date.timeIntervalSinceReferenceDate + 978_307_200) * 1000 + 0.5
        guard raw.isFinite,
              raw >= Double(ISO8601.minRoundTripMilliseconds),
              raw < Double(ISO8601.maxRoundTripMilliseconds) + 1 else {
            throw LocusKitError.invalidContent("conflict proposal timestamp must be finite and within years 0001...9999")
        }
        return ISO8601.epochMilliseconds(from: date)
    }

    private static func drawerMaterial(_ drawer: Drawer) throws -> Data {
        var material = Data()
        for value in [drawer.id, drawer.parentNodeId, drawer.content, drawer.subject ?? "", drawer.addedBy] {
            append(value, to: &material)
        }
        // The absent tombstone sentinel cannot be a supported timestamp.
        for value in [try epochMilliseconds(drawer.eventTime), try epochMilliseconds(drawer.filedAt),
                      drawer.adjectiveBitmap, drawer.operationalBitmap,
                      try drawer.tombstonedAt.map { try epochMilliseconds($0) } ?? Int64.min] {
            append(UInt64(bitPattern: value), to: &material)
        }
        return material
    }

    private static func append(_ value: String, to material: inout Data) {
        append(UInt64(value.utf8.count), to: &material)
        material.append(contentsOf: value.utf8)
    }

    private static func append(_ value: UInt64, to material: inout Data) {
        for shift in stride(from: 56, through: 0, by: -8) {
            material.append(UInt8(truncatingIfNeeded: value >> shift))
        }
    }

    private static func hexDigest(_ material: Data) -> String {
        SHA256.hash(data: material).map { String(format: "%02x", $0) }.joined()
    }
}
