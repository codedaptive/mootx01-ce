import Foundation

extension HNSWIndex {
    // MARK: - SplitMix64 RNG

    /// Advance state and return the next pseudorandom UInt64.
    ///
    /// SplitMix64 (Vigna 2015): one-state, zero-avalanche, good statistical
    /// properties.
    private func nextRandom() -> UInt64 {
        rngState &+= 0x9e3779b97f4a7c15
        var z: UInt64 = rngState
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }

    /// Draw a HNSW node level from the geometric distribution.
    ///
    /// Formula: `floor(-ln(u) × mL)` where u ~ Uniform(0,1), mL = 1/ln(M).
    /// Always ≥ 0 (every node appears at layer 0). Approximately 1/M of nodes
    /// appear at layer 1, 1/M² at layer 2, and so on.
    func assignLevel() -> Int {
        // Map UInt64 to uniform (0,1) using top 53 bits (IEEE-754 double mantissa).
        let u = Double(nextRandom() >> 11) * (1.0 / Double(1 << 53))
        let level = Int(-log(max(u, 1e-15)) * hnswML)
        return max(0, level)
    }

    // MARK: - Graph reads

    /// Run `body` with a read-only view of the node, vector and norm arrays.
    ///
    /// Every distance, truncation cut and layer search goes through an
    /// `HNSWGraphReader`, so the sequential `insert` path and the parallel bulk
    /// build run the SAME read code. Mutations happen only outside `body`.
    func withReader<R>(_ body: (HNSWGraphReader) -> R) -> R {
        let d = dim
        return nodes.withUnsafeBufferPointer { n in
            vectors.withUnsafeBufferPointer { v in
                norms.withUnsafeBufferPointer { m in
                    body(HNSWGraphReader(nodes: n, vectors: v, norms: m, dim: d))
                }
            }
        }
    }

    #if DEBUG
    /// Test seam: the stored-norm cosine distance from `probe` to node
    /// `nodeIdx`, through the same `HNSWGraphReader.distance` every graph read
    /// uses. HNSWBuildTests compares it bit for bit with a per-call
    /// recomputation of both norms.
    func storedNormDistanceForTesting(probe: [Float], nodeIdx: Int) -> Float {
        let probeNorm = hnswVectorNorm(probe)
        return probe.withUnsafeBufferPointer { p in
            withReader { $0.distance(p, probeNorm, nodeIdx) }
        }
    }
    #endif

    /// Layer search for an array probe (insert and search paths).
    func searchLayer(
        probe: [Float], probeNorm: Float, entryPts: [Int32], ef: Int, layer: Int
    ) -> [(dist: Float, idx: Int32)] {
        probe.withUnsafeBufferPointer { p in
            withReader { r in
                r.searchLayer(probe: p, probeNorm: probeNorm, entryPts: entryPts, ef: ef, layer: layer)
            }
        }
    }
}
