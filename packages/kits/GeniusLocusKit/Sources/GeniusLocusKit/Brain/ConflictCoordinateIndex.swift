import Foundation
import LocusKit
import SubstrateML

/// In-memory coordinate index: signatures bucketed by (key, dimension).
/// Evaluation is pairwise WITHIN a bucket only — two claims on different
/// coordinates are Irrelevant by construction and never meet. Bucket
/// membership is insertion-ordered and the pair walk is deterministic.
public struct ConflictCoordinateIndex: Sendable {

    /// Per-bucket signature cap (M0 §7 `truncated_buckets`). A coordinate
    /// with more claims than this keeps its FIRST `bucketCap` signatures
    /// in insertion order and reports the bucket as truncated —
    /// bounded work, visible loss, never a silent sample.
    public static let defaultBucketCap = 64

    public let bucketCap: Int
    /// Buckets keyed by `<key>|<dimension>`, insertion-ordered values.
    private(set) var buckets: [String: [ConflictSignature]] = [:]
    /// Bucket keys that hit the cap, in first-truncation order.
    private(set) public var truncatedBucketKeys: [String] = []

    public init(bucketCap: Int = ConflictCoordinateIndex.defaultBucketCap) {
        self.bucketCap = bucketCap
    }

    /// Number of buckets currently truncated (report line: only when > 0).
    public var truncatedBuckets: Int { truncatedBucketKeys.count }

    /// Coordinate bucket key for a signature.
    public static func bucketKey(_ signature: ConflictSignature) -> String {
        "\(signature.key)|\(signature.dimension)"
    }

    /// Insert one signature; drops it (and marks the bucket truncated)
    /// when the bucket is full.
    public mutating func insert(_ signature: ConflictSignature) {
        let key = Self.bucketKey(signature)
        var bucket = buckets[key] ?? []
        guard bucket.count < bucketCap else {
            if !truncatedBucketKeys.contains(key) {
                truncatedBucketKeys.append(key)
            }
            return
        }
        bucket.append(signature)
        buckets[key] = bucket
    }

    /// Insert many, in order.
    public mutating func insert(contentsOf signatures: [ConflictSignature]) {
        for signature in signatures { insert(signature) }
    }

    /// All within-bucket unordered pairs, deterministically ordered:
    /// buckets by sorted bucket key, pairs by (i, j) insertion index.
    /// Self-pairs from the same source drawer are skipped — one drawer
    /// restating its own claim is not a conflict candidate.
    public func pairs() -> [(a: ConflictSignature, b: ConflictSignature)] {
        var result: [(a: ConflictSignature, b: ConflictSignature)] = []
        for key in buckets.keys.sorted() {
            let bucket = buckets[key]!
            guard bucket.count >= 2 else { continue }
            for i in 0..<(bucket.count - 1) {
                for j in (i + 1)..<bucket.count {
                    guard bucket[i].sourceDrawerID != bucket[j].sourceDrawerID
                    else { continue }
                    result.append((a: bucket[i], b: bucket[j]))
                }
            }
        }
        return result
    }
}
