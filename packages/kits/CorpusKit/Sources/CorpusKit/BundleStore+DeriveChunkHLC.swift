import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Derives the full-width chunk HLC for `mootx01 upgrade` (R-322 items 2–3).
    ///
    /// Lifts the packed physical bits to the epoch nearest `createdAt`, taking
    /// the lower candidate on an exact tie, then caps it at `now`. Logical count
    /// and the sign-extended node byte come from the packed HLC. `createdAt`
    /// rounds to the nearest millisecond. `now` takes millisecond n when the Date
    /// is exactly what `Date(timeIntervalSince1970: n / 1000)` builds, and
    /// otherwise floors, so no stamp is later than `now` (R-322 item 3); a
    /// whole-millisecond `now` held as a double just below n floors to n - 1,
    /// 1 ms early, the safe direction. Milliseconds saturate to Int64 bounds; NaN
    /// maps to Int64.min. The result is also clamped to Int64. This is pure: no
    /// clock read or storage access. Both ports share
    /// `Tests/SharedVectors/chunk_hlc_backfill_vectors_v1.json`.
    public static func deriveChunkHLC(packed: UInt64, createdAt: Date, now: Date) -> HLC {
        func saturated(_ value: Double) -> Int64 {
            if value.isNaN || value <= Double(Int64.min) { return .min }
            if value >= Double(Int64.max) { return .max }
            return Int64(value)
        }
        func nearestMilliseconds(_ date: Date) -> Int64 {
            saturated((date.timeIntervalSince1970 * 1000).rounded())
        }
        func nowMilliseconds(_ date: Date) -> Int64 {
            let nearest = nearestMilliseconds(date)
            if Date(timeIntervalSince1970: Double(nearest) / 1000) == date { return nearest }
            return saturated((date.timeIntervalSince1970 * 1000).rounded(.down))
        }

        let stamp = HLC(packed: packed)
        let period: Int128 = 1 << 40
        let reference = Int128(nearestMilliseconds(createdAt))
        // Euclidean remainder keeps the lower candidate below the reference,
        // including dates before the Unix epoch. Int128 holds both neighbours.
        var offset = (reference - Int128(stamp.physicalTime)) % period
        if offset < 0 { offset += period }
        let nearest = reference - offset + (offset > period / 2 ? period : 0)
        return HLC(
            physicalTime: Int64(clamping: min(nearest, Int128(nowMilliseconds(now)))),
            logicalCount: stamp.logicalCount,
            nodeID: stamp.nodeID
        )
    }
}
