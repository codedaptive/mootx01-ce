// DrawerStore+FingerprintBitSeries.swift
//
// Temporal reads: one fingerprint bit as a series over time.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Returns one Bool per time bucket (oldest first): whether any
    /// non-tombstoned drawer captured in that bucket has the given
    /// fingerprint bit set.
    ///
    /// Feeds the FFT rhythm spectrum (substrate math §15.5).
    ///
    /// **Bucket layout** (oldest first, `i` ∈ `[0, bucketCount)`):
    /// ```
    /// lowerᵢ = endingAt − (bucketCount − i) × bucketSeconds
    /// upperᵢ = endingAt − (bucketCount − i − 1) × bucketSeconds
    /// ```
    /// Interval: `[lowerᵢ, upperᵢ)` — lower inclusive, upper exclusive — so
    /// a capture exactly on a shared boundary belongs to the later
    /// (higher-timestamp) bucket. The final bucket is `[lower, endingAt]`
    /// (inclusive upper).
    ///
    /// Bit layout: block0 covers bits 0–63, block1 covers 64–127,
    /// block2 covers 128–191, block3 covers 192–255.
    ///
    /// - Parameters:
    ///   - bit: fingerprint bit index in `[0, 255]`.
    ///   - bucketSeconds: width of each bucket in seconds; must be ≥ 1.
    ///   - bucketCount: number of buckets; returns `[]` when 0.
    ///   - endingAt: upper bound of the newest bucket (caller-supplied
    ///     deterministic clock — never call `Date()` inside the kit).
    /// - Throws: `LocusKitError.invalidContent` when `bit ∉ [0, 255]` or
    ///   `bucketSeconds < 1`.
    public func fingerprintBitSeries(
        bit: Int,
        bucketSeconds: Int,
        bucketCount: Int,
        endingAt: Date
    ) async throws -> [Bool] {
        guard bit >= 0 && bit <= 255 else {
            throw LocusKitError.invalidContent(
                "fingerprintBitSeries: bit \(bit) out of range [0, 255]"
            )
        }
        guard bucketSeconds >= 1 else {
            throw LocusKitError.invalidContent(
                "fingerprintBitSeries: bucketSeconds \(bucketSeconds) must be ≥ 1"
            )
        }
        guard bucketCount > 0 else { return [] }

        let windowStart = endingAt.addingTimeInterval(
            Double(-bucketCount) * Double(bucketSeconds)
        )
        let rows = try await storage.rowStore.query(
            table: "drawers",
            where: .and([
                Self.captureTimeInRangePredicate(lower: windowStart, upper: endingAt),
                .isNull(Column(table: "drawers", name: "tombstonedAt"))
            ]),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        // Pre-compute (effectiveCaptureTime, fingerprint) for all drawers in the window.
        // drawer.eventTime already carries the ING-01 filedAt backfill from
        // drawerFromRow. The fingerprint itself is read from the persisted
        // content_fingerprint column (LocusKitSchema v9), not recomputed —
        // see `fingerprintsCaptured` (DrawerStore+FingerprintsCaptured.swift).
        let captures: [(time: Date, fp: Fingerprint256)] = try rows.map { row in
            let drawer = try Self.drawerFromRow(row)
            return (time: drawer.eventTime, fp: try Self.storedFingerprint(row, drawerId: drawer.id))
        }

        return (0..<bucketCount).map { i in
            let bucketLower = endingAt.addingTimeInterval(
                Double(-(bucketCount - i)) * Double(bucketSeconds)
            )
            let isLastBucket = (i == bucketCount - 1)
            // Check whether any capture falls in this bucket AND has the target bit set.
            return captures.contains { entry in
                let inBucket: Bool
                if isLastBucket {
                    // Final bucket: [lower, endingAt] inclusive upper.
                    inBucket = entry.time >= bucketLower && entry.time <= endingAt
                } else {
                    // [lower, upper): exclusive upper so edge belongs to the later bucket.
                    let bucketUpper = endingAt.addingTimeInterval(
                        Double(-(bucketCount - i - 1)) * Double(bucketSeconds)
                    )
                    inBucket = entry.time >= bucketLower && entry.time < bucketUpper
                }
                return inBucket && Self.isBitSet(entry.fp, bit: bit)
            }
        }
    }

    /// Returns true when the given bit (0-based) is set in `fp`.
    /// Callers must pre-validate that bit ∈ [0, 255].
    /// Layout: block0 = bits 0–63, block1 = 64–127, block2 = 128–191, block3 = 192–255.
    private static func isBitSet(_ fp: Fingerprint256, bit: Int) -> Bool {
        switch bit {
        case 0..<64:    return (fp.block0 >> UInt64(bit)) & 1 != 0
        case 64..<128:  return (fp.block1 >> UInt64(bit - 64)) & 1 != 0
        case 128..<192: return (fp.block2 >> UInt64(bit - 128)) & 1 != 0
        default:        return (fp.block3 >> UInt64(bit - 192)) & 1 != 0
        }
    }
}
