import Foundation
import NeuronKit

/// Dataset column entropy entry point. Reuses NeuronKit.complexity over
/// user-supplied column value arrays.
///
/// This is the dataset counterpart of the `Complexity` lens. Instead of
/// deriving count distributions from recalled Drawer fields, it takes raw
/// column values from the tool layer, which fetches them from DatasetStore.
/// Counts are Float32. The entropy is Shannon entropy, with optional mutual
/// information.
///
/// Null handling: nil values in `columnA`/`columnB` are excluded from the
/// entropy computation and counted in `nullCount`. In the two-column (mutual
/// information) case, a row where EITHER column is nil is excluded from both
/// distributions. Only jointly non-null pairs contribute.
///
/// Determinism: distinct values are sorted alphabetically before counts are
/// built. Entropy does not depend on bin order, but a fixed order makes the
/// joint matrix reproducible for mutual information.
public enum DatasetComplexity {

    /// Output of a single- or two-column entropy computation.
    public struct ColumnEntropyOutput: Sendable, Equatable {
        /// Entropy (and optional mutual information) from NeuronKit.complexity.
        /// entropyA is the entropy of columnA. entropyB and mutualInformation
        /// are non-nil only when columnB is supplied.
        public let result: ComplexityResult
        /// Number of non-null values included in the entropy computation.
        /// For the two-column case this is the count of rows where BOTH
        /// columns are non-null.
        public let nonNullCount: Int
        /// Number of values (rows) excluded because at least one column is nil.
        public let nullCount: Int

        public init(result: ComplexityResult, nonNullCount: Int, nullCount: Int) {
            self.result = result
            self.nonNullCount = nonNullCount
            self.nullCount = nullCount
        }
    }

    /// Compute Shannon entropy of a column's value distribution, and optionally
    /// mutual information between two columns.
    ///
    /// - Parameters:
    ///   - columnA: String values for the first column. nil entries are nulls.
    ///   - columnB: Optional second column; when non-nil, mutual information
    ///     between columnA and columnB is computed over jointly non-null rows.
    /// - Returns: Entropy output wrapping the NeuronKit ComplexityResult.
    ///   Empty (all-null) input yields entropyA = 0.0 (B-8).
    public static func runColumn(
        columnA: [String?],
        columnB: [String?]? = nil
    ) -> ColumnEntropyOutput {
        if let b = columnB {
            return runTwoColumn(columnA: columnA, columnB: b)
        } else {
            return runSingleColumn(columnA: columnA)
        }
    }

    // MARK: - Private helpers

    private static func runSingleColumn(columnA: [String?]) -> ColumnEntropyOutput {
        let nullCount = columnA.filter { $0 == nil }.count
        let nonNull = columnA.compactMap { $0 }
        let (counts, _) = frequencyCounts(from: nonNull)
        let result = NeuronKit.complexity(countsA: counts, countsB: nil, joint: nil)
        return ColumnEntropyOutput(result: result, nonNullCount: nonNull.count, nullCount: nullCount)
    }

    private static func runTwoColumn(columnA: [String?], columnB: [String?]) -> ColumnEntropyOutput {
        // Only rows where BOTH columns are non-null contribute.
        var pairsA: [String] = []
        var pairsB: [String] = []
        var nullCount = 0
        for (av, bv) in zip(columnA, columnB) {
            if let a = av, let b = bv {
                pairsA.append(a)
                pairsB.append(b)
            } else {
                nullCount += 1
            }
        }
        let (countsA, keysA) = frequencyCounts(from: pairsA)
        let (countsB, keysB) = frequencyCounts(from: pairsB)
        let joint = buildJointMatrix(pairsA: pairsA, pairsB: pairsB, keysA: keysA, keysB: keysB)
        let result = NeuronKit.complexity(countsA: countsA, countsB: countsB, joint: joint)
        return ColumnEntropyOutput(result: result, nonNullCount: pairsA.count, nullCount: nullCount)
    }

    /// Build the frequency counts for `values`. Returns (counts, keys), with keys
    /// sorted alphabetically so bin order is deterministic.
    private static func frequencyCounts(from values: [String]) -> ([Float32], [String]) {
        var freq: [String: Int] = [:]
        for v in values {
            freq[v, default: 0] += 1
        }
        let keys = freq.keys.sorted()
        return (keys.map { Float32(freq[$0]!) }, keys)
    }

    /// Build the joint count matrix for mutual information.
    ///
    /// joint[i][j] = count of rows where columnA=keysA[i] AND columnB=keysB[j].
    /// Keys are the sorted distinct values of each column, in the same order as
    /// frequencyCounts.
    private static func buildJointMatrix(
        pairsA: [String],
        pairsB: [String],
        keysA: [String],
        keysB: [String]
    ) -> [[Float32]] {
        let idxA = Dictionary(uniqueKeysWithValues: keysA.enumerated().map { ($1, $0) })
        let idxB = Dictionary(uniqueKeysWithValues: keysB.enumerated().map { ($1, $0) })
        var matrix = [[Float32]](
            repeating: [Float32](repeating: 0, count: keysB.count),
            count: keysA.count)
        for (va, vb) in zip(pairsA, pairsB) {
            if let ia = idxA[va], let ib = idxB[vb] {
                matrix[ia][ib] += 1
            }
        }
        return matrix
    }
}
