import CorpusKit
import EngramLib
import Foundation
import SynapseKit

extension GeniusLocusKit {
    /// Register the index state of `handle`'s Corpus: the `corpus_index_state`
    /// table on the storage the Corpus was opened over. Every shared-VectorStore
    /// read of the estate then drops what CorpusKit has tombstoned.
    func registerCorpusIndexState(_ indexState: CorpusIndexStateStore, for handle: EstateHandle) {
        // A recall's cached fetch never outlives this change.
        bumpRecallGeneration(handle)
        corpusIndexStates[handle] = indexState
    }
}
