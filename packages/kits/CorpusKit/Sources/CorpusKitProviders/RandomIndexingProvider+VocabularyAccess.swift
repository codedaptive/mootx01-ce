import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    // MARK: Vocabulary access (for conformance tests)

    /// Return the raw (unnormalised) context vector for a term, or nil
    /// if the term is OOV. Used by conformance tests to verify index
    /// vector accumulation without triggering the full embed pipeline.
    public func contextVector(forTerm term: String) -> [Float]? {
        vocab[term.lowercased()]
    }

    /// The fitted smoothed IDF weight of a vocabulary term, or nil when the
    /// term is OOV or the basis is not finalized. Conformance-test accessor.
    public func inverseDocumentFrequency(forTerm term: String) -> Float? {
        idfTable[term.lowercased()]
    }

    /// The fitted unit corpus-mean direction (D long), or empty when the
    /// basis is not finalized or no term contributed. Conformance-test accessor.
    public var corpusMeanDirection: [Float] { meanDirection }

    /// The current trained vocabulary size.
    public var vocabularySize: Int { vocab.count }

    /// Number of documents folded by `train` (the IDF corpus size N).
    public var documentCount: Int { counts.documentCount }
}
