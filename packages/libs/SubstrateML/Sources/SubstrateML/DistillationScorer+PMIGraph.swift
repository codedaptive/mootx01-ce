// DistillationScorer+PMIGraph.swift
//
// The PMI coherence graph of `DistillationScorer` (DistillationScorer.swift).

import Foundation

extension DistillationScorer {
    /// Build the PMI feature coherence graph over threshold-passing features per §4.
    ///
    /// PMI(f_j, f_k) = log₂(p(j∧k) / (p(j) × p(k))).
    /// An edge exists iff PMI > 0 — features co-occur more than their individual
    /// frequencies would predict, indicating semantic relatedness.
    ///
    /// Connected components are sorted by total weighted docFrequency descending
    /// so components[0] is always the dominant semantic cluster.
    ///
    /// - Parameters:
    ///   - thresholdFeatures: V_thresh — features that passed the structural (recurrence) threshold.
    ///   - incidenceMatrix: Row i column j is true iff thresholdFeatures[j] ∈ memory i.
    ///   - M: Number of memories in the cluster.
    public static func buildPMIGraph(
        thresholdFeatures: [ExtractedFeature],
        incidenceMatrix: [[Bool]],
        M: Int
    ) -> FeatureGraph {
        let n = thresholdFeatures.count
        guard n > 0, M > 0 else {
            return FeatureGraph(nodes: thresholdFeatures, pmiMatrix: [], components: [])
        }
        // Reject too few rows or any short row; retain nodes but omit the matrix and components.
        // The first M rows are indexed below, so undersized inputs could otherwise trap.
        if incidenceMatrix.count < M || incidenceMatrix.contains(where: { $0.count < n }) {
            return FeatureGraph(nodes: thresholdFeatures, pmiMatrix: [], components: [])
        }
        let mFloat = Float32(M)

        // Compute marginal probabilities p(j) = df(f_j) from incidence columns
        var pMarginal = [Float32](repeating: 0, count: n)
        for j in 0..<n {
            var count: Float32 = 0
            for i in 0..<M where incidenceMatrix[i][j] { count += 1 }
            pMarginal[j] = count / mFloat
        }

        // Compute PMI matrix and positive-edge adjacency
        var pmi = [[Float32]](repeating: [Float32](repeating: 0, count: n), count: n)
        var adjacency = [[Bool]](repeating: [Bool](repeating: false, count: n), count: n)

        for j in 0..<n {
            for k in (j + 1)..<n {
                // Joint probability: fraction of memories containing both features
                var jointCount: Float32 = 0
                for i in 0..<M where incidenceMatrix[i][j] && incidenceMatrix[i][k] {
                    jointCount += 1
                }
                let pJoint = jointCount / mFloat
                let pProduct = pMarginal[j] * pMarginal[k]

                // PMI = log₂(p(j∧k) / (p(j)·p(k))); -infinity when joint = 0
                let pmiValue: Float32 = (pJoint > 0 && pProduct > 0)
                    ? log2(pJoint / pProduct)
                    : -.infinity

                pmi[j][k] = pmiValue
                pmi[k][j] = pmiValue  // symmetric

                if pmiValue > 0 {
                    adjacency[j][k] = true
                    adjacency[k][j] = true
                }
            }
        }

        // Find connected components via DFS, then sort by total weighted docFrequency
        var components = findConnectedComponents(nodeCount: n, adjacency: adjacency)
        components.sort { a, b in
            let wA = a.reduce(Float32(0)) { $0 + thresholdFeatures[$1].weightedDocFrequency }
            let wB = b.reduce(Float32(0)) { $0 + thresholdFeatures[$1].weightedDocFrequency }
            return wA > wB
        }

        return FeatureGraph(nodes: thresholdFeatures, pmiMatrix: pmi, components: components)
    }

    // MARK: - Private helpers

    /// DFS-based connected component discovery over a symmetric adjacency matrix.
    /// O(n²) for n nodes — acceptable for |V_thresh| ≤ 150.
    private static func findConnectedComponents(
        nodeCount: Int,
        adjacency: [[Bool]]
    ) -> [[Int]] {
        var visited = [Bool](repeating: false, count: nodeCount)
        var components: [[Int]] = []

        for start in 0..<nodeCount {
            guard !visited[start] else { continue }
            var component: [Int] = []
            var stack = [start]
            while !stack.isEmpty {
                let node = stack.removeLast()
                guard !visited[node] else { continue }
                visited[node] = true
                component.append(node)
                for neighbor in 0..<nodeCount where !visited[neighbor] && adjacency[node][neighbor] {
                    stack.append(neighbor)
                }
            }
            components.append(component)
        }
        return components
    }
}
