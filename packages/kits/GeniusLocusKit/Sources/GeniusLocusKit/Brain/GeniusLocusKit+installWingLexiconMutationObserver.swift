import CorpusKit
import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Installed on Locus's canonical transaction seam. Each source
    /// transaction gets one `WingLexiconMutationSession`: per drawer row it
    /// resolves the old and new wing on the supplied transaction rows and
    /// builds the documents; at finish it folds each wing once. No Estate actor
    /// or second connection is touched while the source write holds the
    /// database transaction.
    internal func installWingLexiconMutationObserver(_ handle: EstateHandle,
        corpus: CorpusContentEngine) async {
        guard let estate = registry[handle] else { return }
        let storage = await corpus.scopedLSAResources().storage
        _ = await estate.installSourceMutationObserver(backing: storage,
            observer: WingLexiconMutationObserver(store: WingLexiconStore(storage: storage)))
    }
}
