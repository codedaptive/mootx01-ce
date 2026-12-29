import SubstrateKernel

extension EngramLib {

    // MARK: - Session

    /// A handle to the module's shared kernel, for call sites that
    /// make many calls in a row. Results match the static methods
    /// exactly, because both use the same kernel.
    ///
    /// Sessions are `Sendable` and safe to share across tasks.
    public struct Session: Sendable {
        /// The module's shared kernel, copied in when the Session is created.
        /// Every Session and the static API hold the same instance.
        let k: any SubstrateKernel

        /// Create a Session on the module's shared kernel. Equivalent to
        /// `EngramLib.session()`.
        public init() {
            self.k = _engramLibCachedKernel
        }

        /// Hamming distance between two engrams. Same result as
        /// `EngramLib.distance(_:_:)`.
        public func distance(_ a: Engram, _ b: Engram) -> Int {
            return k.hammingDistance256(a, b)
        }

        /// Hamming distance from probe to every candidate. Same result as
        /// `EngramLib.distances(probe:candidates:)`.
        public func distances(probe: Engram,
                              candidates: [Engram]) -> [Int] {
            guard !candidates.isEmpty else { return [] }
            return k.hammingDistanceBatch(
                probe: probe, candidates: candidates)
        }

        /// The k nearest candidates, sorted by distance then index. Same
        /// result as `EngramLib.findNearest(probe:in:k:)`.
        public func findNearest(probe: Engram,
                                in candidates: [Engram],
                                k: Int) -> [Match] {
            guard k > 0, !candidates.isEmpty else { return [] }
            let raw = self.k.hammingTopK(
                probe: probe, candidates: candidates, k: k)
            return raw.map { Match(index: $0.index, distance: $0.distance) }
        }

        /// Candidates within `maxDistance` of the probe, sorted by distance
        /// then index. Same result as `EngramLib.findWithin(probe:in:maxDistance:)`.
        public func findWithin(probe: Engram,
                               in candidates: [Engram],
                               maxDistance: Int) -> [Match] {
            guard !candidates.isEmpty, maxDistance >= 0 else { return [] }
            let ds = self.distances(probe: probe, candidates: candidates)
            var hits: [Match] = []
            // Same cap as the static findWithin: a small initial reservation,
            // since a radius search is expected to keep few matches. The array
            // grows past 64 if more match.
            hits.reserveCapacity(min(candidates.count, 64))
            for i in 0..<ds.count where ds[i] <= maxDistance {
                hits.append(Match(index: i, distance: ds[i]))
            }
            hits.sort { lhs, rhs in
                if lhs.distance != rhs.distance { return lhs.distance < rhs.distance }
                return lhs.index < rhs.index
            }
            return hits
        }

        /// Bitwise OR over the set. Same result as `EngramLib.union(_:)`.
        public func union(_ engrams: [Engram]) -> Engram {
            return k.orReduce256(engrams)
        }
    }
}
