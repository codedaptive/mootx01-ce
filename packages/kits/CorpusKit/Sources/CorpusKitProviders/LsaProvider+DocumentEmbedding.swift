import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

extension LsaProvider {

    // MARK: Document embedding (training documents)

    /// Return the k-dimensional LSA document embedding for training
    /// document at index `docIdx`.
    ///
    /// For documents in the training corpus the exact document projection
    /// is U[docIdx] · Σ (L2-normalised). Only valid after finalize().
    ///
    /// - Returns: L2-normalised k-dim float vector, or nil if docIdx is
    ///   out of range or finalize() has not been called.
    public func documentEmbedding(at docIdx: Int) -> [Float]? {
        guard let svdResult = svd, docIdx >= 0, docIdx < counts.documentCount else { return nil }
        let k = svdResult.rank
        // docVec[r] = U[docIdx][r] * sigma[r]
        var docVec = [Float](repeating: 0, count: k)
        for r in 0..<k {
            docVec[r] = svdResult.U[docIdx][r] * svdResult.singularValues[r]
        }
        let normalised = FloatVecOps.l2Normalize(docVec)
        let allZero = normalised.allSatisfy { $0 == 0 }
        return allZero ? nil : normalised
    }
}
