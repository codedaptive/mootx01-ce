import Foundation

/// Bounded top-`k` list for the float table scan, kept ordered best-first.
///
/// `offer` takes the candidate by reference and keeps it only when it earns a
/// place, so a scan that keeps `k` results makes no allocation per candidate:
/// not for a vector, not for a key, not for a rejected row (an item id is a
/// `String` the storage row already owns, so keeping it is a retain). The
/// payload hash that breaks distance ties is computed only when a candidate
/// is not strictly worse than the current worst, which is a small fraction of
/// a long scan.
internal struct FloatScanTopK {
    /// One retained candidate.
    struct Entry {
        let distance: Float
        let vecHash: UInt64
        let itemID: String
        let vectorIndex: UInt32
    }

    private let k: Int
    private let nearest: Bool
    /// Best first (index 0), worst last. At most `k` entries.
    private var entries: [Entry]

    /// A list keeping the `k` smallest distances (`nearest`) or the `k`
    /// largest. Capacity for 64 entries is reserved up front; a larger `k`
    /// grows the list as it fills.
    init(k: Int, nearest: Bool) {
        self.k = max(k, 0)
        self.nearest = nearest
        self.entries = []
        self.entries.reserveCapacity(min(self.k, 64))
    }

    /// True when the candidate ranks strictly before `other`: better distance
    /// (smaller for nearest, larger for farthest), then smaller vecHash, then
    /// smaller itemID, then smaller vectorIndex. The itemID comparison is the
    /// one `VectorRecordKey <` makes, so the list agrees with the resident
    /// float index.
    private func ranksBefore(
        distance: Float, vecHash: UInt64, itemID: String, vectorIndex: UInt32, other: Entry
    ) -> Bool {
        if distance != other.distance {
            return nearest ? distance < other.distance : distance > other.distance
        }
        if vecHash != other.vecHash { return vecHash < other.vecHash }
        if itemID != other.itemID { return itemID < other.itemID }
        return vectorIndex < other.vectorIndex
    }

    /// Offer one candidate: its `distance`, the raw `payload` bytes it was
    /// scored from (hashed for the tie-break), and its key parts.
    mutating func offer(
        distance: Float, payload: UnsafeRawBufferPointer, itemID: String, vectorIndex: UInt32
    ) {
        if k == 0 { return }
        let full = entries.count >= k
        if full {
            // A strictly worse distance loses without looking at the payload.
            // NaN compares unequal to everything and ranks before nothing,
            // so it is rejected here once the list is full.
            let worst = entries[entries.count - 1].distance
            if distance != worst {
                let better = nearest ? distance < worst : distance > worst
                if !better { return }
            }
        }
        let vecHash = fnv1a64(payload)
        if full {
            let worst = entries[entries.count - 1]
            if !ranksBefore(distance: distance, vecHash: vecHash, itemID: itemID,
                            vectorIndex: vectorIndex, other: worst) {
                return
            }
            entries.removeLast()
        }
        var at = entries.count
        while at > 0, ranksBefore(distance: distance, vecHash: vecHash, itemID: itemID,
                                  vectorIndex: vectorIndex, other: entries[at - 1]) {
            at -= 1
        }
        entries.insert(Entry(distance: distance, vecHash: vecHash, itemID: itemID,
                             vectorIndex: vectorIndex), at: at)
    }

    /// The retained candidates as `(distance, itemID)`, best first.
    var matches: [(distance: Float, itemID: String)] {
        entries.map { (distance: $0.distance, itemID: $0.itemID) }
    }

    /// Number of candidates currently retained.
    var count: Int { entries.count }
}
