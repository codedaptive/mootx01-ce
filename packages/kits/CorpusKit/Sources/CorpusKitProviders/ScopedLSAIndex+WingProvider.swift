import CorpusKit
import Foundation
import PersistenceKit
import SynapseKit

extension ScopedLSAIndex {
    /// Keep every wing term: the caller bounds the full matrix instead of thinning rare terms.
    nonisolated static func wingProvider(
        modelID: String, documents: [ScopedLSADocument]
    ) -> (provider: LsaProvider, vocabularySize: Int) {
        let vocabularySize = Set(documents.flatMap { defaultKeywordTokens($0.text) }).count
        return (LsaProvider(modelID: modelID, reducedVocabCap: vocabularySize), vocabularySize)
    }
}
