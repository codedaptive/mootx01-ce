import Foundation

extension FloatBruteForceIndex {
    /// k-nearest neighbours by a float metric, optionally filtered.
    ///
    /// Performs a complete linear scan. Complexity: O(n × d) where d is
    /// the vector dimensionality (stride / 4). Results are sorted by
    /// distance ascending, then vecHash ascending, then key ascending.
    ///
    /// Throws SynapseKitError.invalidPayload if:
    ///   - probe.kind is not .float32
    ///   - metric is not a float metric (.binary metrics are binary-lane only)
    ///   - probe.dim does not match the index's stride (dim × 4 bytes)
    public func search(
        probe: VectorPayload,
        metric: DenseMetric,
        k: Int,
        filter: MetadataFilter?
    ) async throws -> [DenseHit] {
        guard probe.kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.search: probe.kind=\(probe.kind); expected .float32")
        }
        guard case .float(let distanceMetric) = metric else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.search: metric=\(metric) is not a float metric; use the binary lane for binary metrics")
        }
        guard let arr = array else {
            return []
        }
        guard arr.kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.search: resident array kind=\(arr.kind); expected .float32")
        }
        let expectedByteCount = Int(probe.dim) * 4
        guard probe.bytes.count == expectedByteCount else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.search: probe has \(probe.bytes.count) bytes; expected \(expectedByteCount) for dim=\(probe.dim)")
        }
        guard Int(arr.stride) == expectedByteCount else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.search: array stride=\(arr.stride) does not match probe dim×4=\(expectedByteCount)")
        }

        // Nearest = smaller distance first (the DenseIndex contract).
        let scored = try scan(probe: probe, metric: distanceMetric, arr: arr, filter: filter)
        return rank(scored, k: k, metric: metric, direction: .nearest)
    }

    /// k-FARTHEST neighbours by a float metric — the most DISSIMILAR
    /// vectors first (anti-similarity retrieval).
    ///
    /// Reuses the same linear scan and requested metric as `search`; the sort
    /// is distance descending instead of ascending.
    ///
    /// The farthest results cannot be found by negating a
    /// nearest-list: the farthest items are not in the nearest top-K at
    /// all, so the index must rank by the opposite end. That is exactly
    /// what this method does.
    ///
    /// Tie-break stays (vecHash ASC, key ASC) (identical to `search`) so two
    /// items at the same distance order the same in both directions — the
    /// determinism contract holds regardless of direction.
    ///
    /// Throws the same `SynapseKitError.invalidPayload` cases as `search`.
    public func searchFarthest(
        probe: VectorPayload,
        metric: DenseMetric,
        k: Int,
        filter: MetadataFilter?
    ) async throws -> [DenseHit] {
        guard probe.kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.searchFarthest: probe.kind=\(probe.kind); expected .float32")
        }
        guard case .float(let distanceMetric) = metric else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.searchFarthest: metric=\(metric) is not a float metric; use the binary lane for binary metrics")
        }
        guard let arr = array else {
            return []
        }
        guard arr.kind == .float32 else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.searchFarthest: resident array kind=\(arr.kind); expected .float32")
        }
        let expectedByteCount = Int(probe.dim) * 4
        guard probe.bytes.count == expectedByteCount else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.searchFarthest: probe has \(probe.bytes.count) bytes; expected \(expectedByteCount) for dim=\(probe.dim)")
        }
        guard Int(arr.stride) == expectedByteCount else {
            throw SynapseKitError.invalidPayload(
                "FloatBruteForceIndex.searchFarthest: array stride=\(arr.stride) does not match probe dim×4=\(expectedByteCount)")
        }

        let scored = try scan(probe: probe, metric: distanceMetric, arr: arr, filter: filter)
        return rank(scored, k: k, metric: metric, direction: .farthest)
    }
}
