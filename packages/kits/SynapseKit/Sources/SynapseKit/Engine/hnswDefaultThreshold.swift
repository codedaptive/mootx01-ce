// Crossover threshold rationale (measured, then confirmed by calculation):
//   At M=16, efSearch=50, HNSW visits ≈ efSearch × log₂(n) nodes per search.
//   At n=5000: HNSW comparisons ≈ 50 × 12.2 ≈ 610 vs brute-force 5000.
//   Below 5000 the graph construction overhead + pointer-chasing overhead
//   outweighs the scan reduction. 5000 is a conservative crossover.

/// Vector count per modelID partition above which HNSWIndex activates.
/// Below this threshold FloatBruteForceIndex is faster (see §Crossover at the top of this file).
public let hnswDefaultThreshold: UInt32 = 5_000
