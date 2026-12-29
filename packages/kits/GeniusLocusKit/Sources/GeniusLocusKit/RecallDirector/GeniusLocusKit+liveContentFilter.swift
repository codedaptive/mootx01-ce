import CorpusKit
import EngramLib
import Foundation
import SynapseKit

extension GeniusLocusKit {
    /// The tombstone filter for reads of `handle`'s shared VectorStore.
    func liveContentFilter(for handle: EstateHandle) -> LiveContentFilter {
        LiveContentFilter(indexState: corpusIndexStates[handle])
    }
}
