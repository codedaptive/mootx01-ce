// IncrementalCentroid.swift
//
// A container's running sum, span count and member digest, folded one source at a time.

import Foundation

/// The additive state of one container in one encoder vector space: a running
/// sum and span count, plus the member count and an order-independent digest
/// of the members (`SourceSetDigest` over `"<sourceID>:<revision>"`). It does
/// not hold the members: each member's `Contribution` is stored by the caller
/// in its own keyed row, so folding a batch costs the batch, not the
/// container. A space includes the scoped model identity, generation,
/// representation and slot, never just dimension.
public struct IncrementalCentroid: Codable, Sendable, Equatable {
    /// What one member source added: the caller persists it beside (not
    /// inside) the accumulator and hands it back to `remove`.
    public struct Contribution: Codable, Sendable, Equatable {
        /// The source's revision under this container (content, placement, coefficients).
        public let revision: String
        /// Spans the source added to `count`.
        public let count: Int
        /// Digest of the coefficients that were added, so a later removal can
        /// prove a live input is exactly what was summed.
        public let valueRevision: String
        public init(revision: String, count: Int, valueRevision: String) {
            self.revision = revision; self.count = count; self.valueRevision = valueRevision
        }
    }
    enum CodingKeys: String, CodingKey { case spaceID = "spaceId", sum, count, members, needsRebuild }
    public let spaceID: String
    public private(set) var sum: [Float]
    public private(set) var count: Int = 0
    public private(set) var members = SourceSetDigest()
    public private(set) var needsRebuild = false
    public init(spaceID: String, dimension: Int) {
        self.spaceID = spaceID; self.sum = Array(repeating: 0, count: max(0, dimension))
    }
    /// Distinct member sources: the privacy floor counts these, not spans.
    public var sourceCount: Int { members.count }
    public var publishable: Bool {
        !needsRebuild && sourceCount >= 3 && count > 0 && !sum.isEmpty && sum.allSatisfy(\.isFinite)
    }
    public var mean: [Float] { count > 0 ? sum.map { $0 / Float(count) } : [] }
    /// Order-independent identity of the member set in this space: changes
    /// whenever a member joins, leaves or changes revision, and is the same
    /// for the same members however they were folded.
    public var revision: String { members.revision(label: spaceID) }

    /// Add a source that is not currently a member.
    ///
    /// - Returns: the contribution to persist for the source, or nil when
    ///   `vectors` is empty (nothing was added).
    /// - Throws: `ContainerCentroidError.incompatibleSpace` for another space
    ///   or dimension; `.invalidVector` for a non-finite value. A throw leaves
    ///   the state unchanged.
    @discardableResult
    public mutating func add(sourceID: String, spaceID: String, revision: String,
                             vectors: [[Float]], valueRevision: String = "") throws -> Contribution? {
        guard spaceID == self.spaceID else { throw ContainerCentroidError.incompatibleSpace }
        guard !vectors.isEmpty else { return nil }
        var nextSum = sum
        for vector in vectors {
            guard !vector.isEmpty, vector.count == sum.count else { throw ContainerCentroidError.incompatibleSpace }
            guard vector.allSatisfy(\.isFinite) else { throw ContainerCentroidError.invalidVector }
            for i in vector.indices { nextSum[i] += vector[i] }
        }
        guard nextSum.allSatisfy(\.isFinite) else { throw ContainerCentroidError.invalidVector }
        sum = nextSum; count += vectors.count
        members.insert("\(sourceID):\(revision)")
        return Contribution(revision: revision, count: vectors.count, valueRevision: valueRevision)
    }

    /// Remove a member, given the contribution the caller stored for it.
    /// The sum is subtracted only when the caller's live inputs (`knownSum`,
    /// `knownCount`, `knownRevision`) are exactly what was added; otherwise
    /// the sum can no longer be trusted and `needsRebuild` is set. The
    /// count and member digest always update, so the state stays consistent
    /// with its stored members either way.
    public mutating func remove(sourceID: String, contribution: Contribution,
                                knownSum: [Float]?, knownCount: Int?, knownRevision: String?) {
        if let knownSum, knownSum.count == sum.count, knownCount == contribution.count,
           knownRevision == contribution.valueRevision {
            for i in sum.indices { sum[i] -= knownSum[i] }
        } else {
            needsRebuild = true
        }
        count -= contribution.count
        members.remove("\(sourceID):\(contribution.revision)")
        // An empty state is exact again: nothing left to be wrong about.
        if count <= 0 || members.count <= 0 {
            sum = Array(repeating: 0, count: sum.count); count = 0; needsRebuild = false
        }
    }
}
